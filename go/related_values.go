package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// A relatedValue is a field's value that rows outside the record's own hold, which a save takes from its input and
// writes beside the record's row: the links of a belongs-to-many field, the items of a has-many repeater, the record of
// a has-one's layout, which follow the record, or of a belongs-to's layout, which precedes it, and a relation manager's
// join row. The field is the form's, so its rules, its visibility and its access decide what reaches the value, as they
// do a column's.
type relatedValue interface {
	// load reads the value of each of records into the record.
	load(ctx context.Context, r *resource, records []any) error
	// write writes what the request sent beside the record, and returns the field's change, nil when the value
	// stayed as it was.
	write(ctx context.Context, r *resource, w relatedWrite) (*FieldChange, error)
}

// A relatedWrite is a save's write of a related value beside record, which the save created when before is nil.
type relatedWrite struct {
	record, before any
	// sent is what the request sent for the field.
	sent    any
	written written
	// session made the uploads that a plugin's value may take.
	session string
}

// relatedValueOf returns the related value of input, nil for a field of a column or an extra input.
func relatedValueOf(input bind.Input) relatedValue {
	switch {
	case input.RelatedValue != nil:
		return pluginValue{input}
	case input.Link != nil:
		return linkValue{input}
	case input.JoinRow:
		return joinRowValue{input}
	case input.JoinRows != nil:
		return joinRowsValue{input}
	case input.Children != nil && input.Children.Precedes():
		return precedingValue{input}
	case input.Children != nil:
		return itemsValue{input}
	}

	return nil
}

// The keys of the records that a belongs-to-many field links, in their order.
type linkValue struct{ input bind.Input }

func (v linkValue) load(ctx context.Context, r *resource, records []any) error {
	return r.model.Load(ctx, records, v.input.Link.Relation)
}

func (v linkValue) write(ctx context.Context, r *resource, w relatedWrite) (*FieldChange, error) {
	link, column := v.input.Link, v.input.Field.Column
	sent, ok := w.sent.([]string)
	if !ok {
		return nil, fmt.Errorf("halogen: the %s field sent %T, not its records' keys", column, w.sent)
	}
	keys, err := link.Keys(sent)
	if err != nil {
		return nil, err
	}
	var synced bool
	if link.Pivot == nil {
		synced, err = r.model.Sync(ctx, w.record, link.Relation, keys)
	} else {
		links := make(map[any]db.Values, len(keys))
		for _, key := range keys {
			links[key] = link.Pivot
		}
		synced, err = r.model.SyncWith(ctx, w.record, link.Relation, links)
	}
	if err != nil || !synced && w.before != nil {
		return nil, err
	}
	if err := v.load(ctx, r, []any{w.record}); err != nil {
		return nil, err
	}
	current, err := r.editAttributes(w.record)
	if err != nil {
		return nil, err
	}
	change := &FieldChange{Field: column, Old: jsontext.Value("null"), New: current[column]}
	if w.before != nil {
		old, err := r.editAttributes(w.before)
		if err != nil {
			return nil, err
		}
		change.Old = old[column]
	}

	return change, nil
}

// The items of a has-many repeater, or the record of a has-one's layout.
type itemsValue struct{ input bind.Input }

func (v itemsValue) load(ctx context.Context, _ *resource, records []any) error {
	for _, record := range records {
		if err := loadChildren(ctx, []bind.Input{v.input}, record, false); err != nil {
			return err
		}
	}

	return nil
}

func (v itemsValue) write(ctx context.Context, _ *resource, w relatedWrite) (*FieldChange, error) {
	children, old := v.input.Children, jsontext.Value("null")
	list, ok := w.sent.(childList)
	if !ok {
		return nil, fmt.Errorf("halogen: the %s field sent %T, not its items", v.input.Field.Column, w.sent)
	}
	items := list.items
	held := reflect.ValueOf(w.record).Elem().FieldByIndex(children.Relation.Index)
	if w.before == nil {
		held.SetZero()
	} else {
		if held.IsNil() {
			if err := loadChildren(ctx, []bind.Input{v.input}, w.record, false); err != nil {
				return nil, err
			}
		}
		var err error
		if old, err = storedItems(children, w.record); err != nil {
			return nil, err
		}
	}
	var wrote bool
	var err error
	if children.One() {
		_, wrote, err = writeRelated(ctx, childList{input: v.input, items: items}, w.record, w.written)
	} else {
		wrote, err = writeItems(ctx, children.Relation.Name, children, w.record, items, w.written.scratch.Elem().FieldByIndex(children.Relation.Index))
	}
	if err != nil || !wrote {
		return nil, err
	}
	if err := loadChildren(ctx, []bind.Input{v.input}, w.record, false); err != nil {
		return nil, err
	}
	current, err := storedItems(children, w.record)
	if err != nil {
		return nil, err
	}

	return &FieldChange{Field: v.input.Field.Column, Old: old, New: current}, nil
}

// The record of a belongs-to's layout, which the save writes before its own, since the record takes its key.
type precedingValue struct{ input bind.Input }

func (v precedingValue) load(ctx context.Context, r *resource, records []any) error {
	return itemsValue(v).load(ctx, r, records)
}

// writeBefore writes the layout's record before record, and returns the foreign key that record takes from it. list
// keeps what the relationship held, for the change that write reports.
func (v precedingValue) writeBefore(ctx context.Context, list *childList, record any, written written) (string, any, error) {
	children := v.input.Children
	var err error
	if list.old, err = storedItems(children, record); err != nil {
		return "", nil, err
	}
	var related any
	if related, list.wrote, err = writeRelated(ctx, *list, record, written); err != nil {
		return "", nil, err
	}
	key := reflect.New(children.Local.Type).Elem()
	if err := setField(key, heldKey(reflect.ValueOf(related).Elem().FieldByIndex(children.Foreign.Index))); err != nil {
		return "", nil, fmt.Errorf("halogen: the %s relationship's foreign key: %w", children.Relation.Name, err)
	}

	return children.Local.Column, key.Interface(), nil
}

// write reports the change that writeBefore made, once the record is written.
func (v precedingValue) write(ctx context.Context, _ *resource, w relatedWrite) (*FieldChange, error) {
	list, ok := w.sent.(childList)
	if !ok {
		return nil, fmt.Errorf("halogen: the %s field sent %T, not its record's values", v.input.Field.Column, w.sent)
	}
	if !list.wrote {
		return nil, nil
	}
	if err := loadChildren(ctx, []bind.Input{v.input}, w.record, false); err != nil {
		return nil, err
	}
	current, err := storedItems(v.input.Children, w.record)
	if err != nil {
		return nil, err
	}

	return &FieldChange{Field: v.input.Field.Column, Old: list.old, New: current}, nil
}

// The links of a belongs-to-many relationship that a repeater's items edit, each a related record's key and its join
// row's values.
type joinRowsValue struct{ input bind.Input }

// The record's attributes read the join rows, since no field of the record holds them.
func (joinRowsValue) load(context.Context, *resource, []any) error {
	return nil
}

func (v joinRowsValue) write(ctx context.Context, r *resource, w relatedWrite) (*FieldChange, error) {
	rows, column := v.input.JoinRows, v.input.Field.Column
	items, ok := w.sent.([]any)
	if !ok {
		return nil, fmt.Errorf("halogen: the %s field sent %T, not its items", column, w.sent)
	}
	old := jsontext.Value("null")
	if w.before != nil {
		var err error
		if old, err = joinRowItems(ctx, rows, w.record); err != nil {
			return nil, err
		}
	}
	links := make(map[any]db.Values, len(items))
	for _, sent := range items {
		item, ok := sent.(bind.Item)
		if !ok {
			return nil, fmt.Errorf("halogen: an item of the %s field is %T, not its values", column, sent)
		}
		row := reflect.New(rows.Item).Elem()
		var key any
		values := db.Values{}
		for _, i := range item.Written {
			input := item.Kind.Inputs[i]
			value, field := item.Wire.Elem().Field(i), row.FieldByIndex(input.Field.Index)
			if input.Dehydrate != nil {
				if err := input.Dehydrate(value, field); err != nil {
					return nil, fmt.Errorf("halogen: the %s field's %s: %w", column, input.Field.Column, err)
				}
			} else {
				field.Set(value)
			}
			if input.Field.Column == rows.Key {
				key = field.Interface()
				continue
			}
			values[input.Field.Column] = field.Interface()
		}
		if key == nil {
			return nil, fmt.Errorf("halogen: an item of the %s field names no record", column)
		}
		links[key] = values
	}
	if _, err := r.model.SyncWith(ctx, w.record, rows.Relation.Name, links); err != nil {
		return nil, err
	}
	current, err := joinRowItems(ctx, rows, w.record)
	if err != nil || sameJSON(old, current) {
		return nil, err
	}

	return &FieldChange{Field: column, Old: old, New: current}, nil
}

// joinRowItems is the items of record's links through rows, in the order of their keys.
func joinRowItems(ctx context.Context, rows *bind.JoinRows, record any) (jsontext.Value, error) {
	relation := rows.Relation
	owner, err := model.KeyField(reflect.TypeOf(record).Elem())
	if err != nil {
		return nil, err
	}
	columns := []string{relation.JoinTable + "." + relation.RelatedColumn + " as " + rows.Key}
	for _, field := range db.Fields(rows.Item.Field(1).Type) {
		columns = append(columns, relation.JoinTable+"."+field.Column)
	}
	found := reflect.New(reflect.SliceOf(rows.Item))
	err = db.Table(relation.JoinTable).
		Select(columns...).
		Where(relation.ParentColumn, "=", reflect.ValueOf(record).Elem().FieldByIndex(owner.Index).Interface()).
		OrderBy(relation.RelatedColumn).
		GetInto(ctx, found.Interface())
	if err != nil {
		return nil, err
	}
	if found.Elem().Len() == 0 {
		return jsontext.Value("[]"), nil
	}

	return json.Marshal(found.Elem().Interface())
}

// addJoinRowItems adds the items of the record's links to attributes, for each repeater of join rows that the form
// has.
func (r *resource) addJoinRowItems(ctx context.Context, attributes schema.ResourceRecord, record any) error {
	for _, input := range r.resolved.inputs {
		if input.JoinRows == nil {
			continue
		}
		items, err := joinRowItems(ctx, input.JoinRows, record)
		if err != nil {
			return err
		}
		attributes[input.Field.Column] = items
	}

	return nil
}

// The join row of a relation manager's record, which the manager's form edits beside the record.
type joinRowValue struct{ input bind.Input }

// The record's attributes read the join row, since no field of the record holds it.
func (joinRowValue) load(context.Context, *resource, []any) error {
	return nil
}

func (v joinRowValue) write(ctx context.Context, r *resource, w relatedWrite) (*FieldChange, error) {
	item, ok := w.sent.(bind.Item)
	if !ok {
		return nil, fmt.Errorf("halogen: the %s field sent %T, not the join row's values", v.input.Field.Column, w.sent)
	}
	if r.relation == nil || r.relation.updateJoined == nil {
		return nil, fmt.Errorf("halogen: the %s resource's form edits a join row outside a relation manager", r.labels.Slug)
	}
	old, err := r.joinRowValues(ctx, w.record)
	if err != nil {
		return nil, err
	}
	row, values := reflect.New(r.relation.joinRow).Elem(), db.Values{}
	for _, i := range item.Written {
		input := item.Kind.Inputs[i]
		value, field := item.Wire.Elem().Field(i), row.FieldByIndex(input.Field.Index)
		if input.Dehydrate != nil {
			if err := input.Dehydrate(value, field); err != nil {
				return nil, fmt.Errorf("halogen: the join row's %s: %w", input.Field.Column, err)
			}
		} else {
			field.Set(value)
		}
		values[input.Field.Column] = field.Interface()
	}
	key, err := model.RouteKey(w.record, r.resolved.keyColumn)
	if err != nil {
		return nil, err
	}
	if err := r.relation.updateJoined(ctx, key, values); err != nil {
		return nil, err
	}
	current, err := r.joinRowValues(ctx, w.record)
	if err != nil || sameJSON(old, current) {
		return nil, err
	}

	return &FieldChange{Field: v.input.Field.Column, Old: old, New: current}, nil
}

func (r *resource) joinRowInput() (bind.Input, bool) {
	i := slices.IndexFunc(r.resolved.inputs, func(input bind.Input) bool { return input.JoinRow })
	if i < 0 {
		return bind.Input{}, false
	}

	return r.resolved.inputs[i], true
}

// addJoinRow adds the join row that links record to the manager's owner to attributes, when the form edits it.
func (r *resource) addJoinRow(ctx context.Context, attributes schema.ResourceRecord, record any) error {
	input, ok := r.joinRowInput()
	if !ok {
		return nil
	}
	values, err := r.joinRowValues(ctx, record)
	attributes[input.Field.Column] = values

	return err
}

// joinRowValues is the join row that links record to the manager's owner, as the values of its fields, null for none.
func (r *resource) joinRowValues(ctx context.Context, record any) (jsontext.Value, error) {
	input, ok := r.joinRowInput()
	if !ok || r.relation == nil || r.relation.joinRows == nil {
		return jsontext.Value("null"), nil
	}
	key, err := model.RouteKey(record, r.resolved.keyColumn)
	if err != nil {
		return nil, err
	}
	found, err := r.relation.joinRows(ctx, r.relation.joinRow, []any{key})
	if err != nil {
		return nil, err
	}
	row, ok := found[fmt.Sprint(key)]
	if !ok {
		return jsontext.Value("null"), nil
	}
	values := schema.ResourceRecord{}
	for _, field := range input.Items.Kinds[0].Inputs {
		value, err := json.Marshal(row.FieldByIndex(field.Field.Index).Interface())
		if err != nil {
			return nil, fmt.Errorf("halogen: the join row's %s: %w", field.Field.Column, err)
		}
		values[field.Field.Column] = value
	}
	encoded, err := json.Marshal(values)

	return jsontext.Value(encoded), err
}

// A plugin's related value, which loads into the record's field that no column holds and writes in rows of its own.
type pluginValue struct{ input bind.Input }

func (v pluginValue) load(ctx context.Context, _ *resource, records []any) error {
	values, err := v.input.RelatedValue.Load(ctx, records)
	if err != nil {
		return err
	}
	for i, record := range records {
		held := reflect.ValueOf(record).Elem().FieldByIndex(v.input.Field.Index)
		if values[i] == nil {
			held.SetZero()
		} else {
			held.Set(reflect.ValueOf(values[i]))
		}
	}

	return nil
}

func (v pluginValue) write(ctx context.Context, r *resource, w relatedWrite) (*FieldChange, error) {
	change, err := v.input.RelatedValue.Save(ctx, w.record, w.sent, r.relatedSave(ctx, v.input, w.session, w.before == nil))
	if err != nil || change == nil {
		return nil, err
	}
	old, err := json.Marshal(change.Old)
	if err != nil {
		return nil, err
	}
	current, err := json.Marshal(change.New)
	if err != nil {
		return nil, err
	}

	return &FieldChange{Field: v.input.Field.Column, Old: old, New: current}, nil
}

// replicateRelated gives replica, the record that a replicate created of source, the plugins' values of source that copy
// themselves, in the replica's save, apart from those of the fields that excluded names.
func (r *resource) replicateRelated(ctx context.Context, source, replica any, excluded []string) error {
	replicated := map[string]bool{}
	for _, input := range r.resolved.inputs {
		if input.RelatedValue == nil || replicated[input.Field.Column] || slices.Contains(excluded, input.Field.Column) {
			continue
		}
		replicated[input.Field.Column] = true
		// A replica's save has no session, so its value takes no upload.
		if err := input.RelatedValue.Replicate(ctx, source, replica, r.relatedSave(ctx, input, "", true)); err != nil {
			return err
		}
	}

	return nil
}

// checkRelatedValues runs the Check of each plugin's value that checked writes, beside its field's rules and record,
// which an edit changes, with the uploads that session made for the field. A Precognition request, asked, gets the
// errors of the fields that it asks about alone.
func (r *resource) checkRelatedValues(ctx context.Context, record any, form validate.Form, checked validate.Checked, session string, asked *validate.Precognition) error {
	for _, i := range checked.Written {
		input := form.Inputs[i]
		if input.RelatedValue == nil {
			continue
		}
		sent := checked.Wire.Elem().Field(i).Interface()
		if input.RecordOptions != nil {
			err := r.checkRecordOptions(ctx, input, record, sent, form.Operation == schema.OperationCreate)
			if asked != nil {
				err = asked.FailuresOf(err)
			}
			if err != nil {
				return err
			}
		}
		check := bind.RelatedCheck{
			Field:   input.Field.Column,
			Creates: form.Operation == schema.OperationCreate,
			Upload: func(ctx context.Context, token string) (files.Token, bool, error) {
				found, problem, err := r.findUpload(ctx, input, session, token)
				return found, problem == "", err
			},
		}
		err := input.RelatedValue.Check(ctx, record, sent, check)
		if asked != nil {
			err = asked.FailuresOf(err)
		}
		if err != nil {
			return err
		}
	}

	return nil
}

// checkRecordOptions refuses a value, sent for input's checkbox list over a related value, that holds a value that is
// neither one of the options that it offers for record nor one that record holds, or a disabled option that record
// doesn't hold.
func (r *resource) checkRecordOptions(ctx context.Context, input bind.Input, record, sent any, creates bool) error {
	var held []string
	if record != nil && !creates {
		var err error
		if held, err = optionValues(reflect.ValueOf(record).Elem().FieldByIndex(input.Field.Index).Interface()); err != nil {
			return err
		}
	}
	chosen, err := optionValues(sent)
	if err != nil {
		return err
	}
	options, err := input.RecordOptions(ctx, record)
	if err != nil {
		return err
	}
	offered := slices.Clone(options.Options)
	for _, group := range options.OptionGroups {
		offered = append(offered, group.Options...)
	}
	for _, value := range chosen {
		isOption := slices.ContainsFunc(offered, func(option schema.SelectOption) bool { return option.Value == value })
		if slices.Contains(held, value) || isOption && !slices.Contains(options.DisabledOptions, value) {
			continue
		}
		var invalid validation.Errors
		invalid.Add(input.Field.Column, messages.Attribute(messages.Message(ctx, "validation.in"), input.Attribute))

		return &web.InputError{Fields: invalid}
	}

	return nil
}

// optionValues returns the options that value, a related value's list as its type holds it, chooses, as text.
func optionValues(value any) ([]string, error) {
	encoded, err := json.Marshal(value)
	if err != nil {
		return nil, err
	}
	var decoded any
	if err := json.Unmarshal(encoded, &decoded); err != nil {
		return nil, err
	}

	return validate.OptionValues(decoded), nil
}

// relatedSave is the save on ctx as the plugin's value of input writes in it, which created its record when created,
// and which takes the uploads that session made for the field.
func (r *resource) relatedSave(ctx context.Context, input bind.Input, session string, created bool) bind.RelatedSave {
	return bind.RelatedSave{
		Field:      input.Field.Column,
		Created:    created,
		OnRollback: func(undo func(context.Context)) { afterTransaction(ctx, db.TransactionRolledBack, undo) },
		Upload: func(ctx context.Context, token string) (files.Token, error) {
			return r.takeUpload(ctx, input, session, token)
		},
	}
}

// takeUpload returns the upload that token names, which session made for input, a plugin's value's field of r's form,
// as a file field's save takes one. The upload goes once the transaction of the save on ctx commits, and stays when it
// rolls back, for the user to save again.
func (r *resource) takeUpload(ctx context.Context, input bind.Input, session, token string) (files.Token, error) {
	found, problem, err := r.findUpload(ctx, input, session, token)
	if err != nil {
		return files.Token{}, err
	}
	if problem != "" {
		var invalid validation.Errors
		invalid.Add(input.Field.Column, problem)
		return files.Token{}, &web.InputError{Fields: invalid}
	}
	afterTransaction(ctx, db.TransactionCommitted, func(ctx context.Context) {
		upload.DeleteAll(ctx, []upload.File{{Storage: files.Storage{Disk: found.Disk}, Path: found.Path}})
	})

	return found, nil
}

// findUpload returns the upload that token names, which session made for input, a plugin's value's field of r's form,
// as a file field's save finds one, or the message that refuses it.
func (r *resource) findUpload(ctx context.Context, input bind.Input, session, token string) (files.Token, string, error) {
	rules, _ := input.UploadRules()

	return upload.Waiting(ctx, session, files.ResourceTarget(r.labels.Slug), input.Field.Column, token, rules, input.AttributeIn(ctx))
}

// afterTransaction runs run once the transaction of the save on ctx has ended with outcome, when ctx's unit of work
// finishes, as the files that a save stored end. Outside a transaction it never runs. The framework reports a panic in
// it, as the save has ended.
func afterTransaction(ctx context.Context, outcome db.TransactionOutcome, run func(context.Context)) {
	transaction, ok := db.ObserveTransaction(ctx)
	if !ok {
		return
	}
	laravel.OnFinish(ctx, func(ctx context.Context) error {
		if ended, done := transaction.Outcome(); done && ended == outcome {
			run(ctx)
		}
		return nil
	})
}
