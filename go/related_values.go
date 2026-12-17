package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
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
	synced, err := r.model.Sync(ctx, w.record, link.Relation, keys)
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
	key, err := model.RouteKey(w.record, r.keyColumn)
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
	i := slices.IndexFunc(r.inputs, func(input bind.Input) bool { return input.JoinRow })
	if i < 0 {
		return bind.Input{}, false
	}

	return r.inputs[i], true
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
	key, err := model.RouteKey(record, r.keyColumn)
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

func (v pluginValue) write(ctx context.Context, _ *resource, w relatedWrite) (*FieldChange, error) {
	change, err := v.input.RelatedValue.Save(ctx, w.record, w.sent, v.input.Field.Column, w.before == nil)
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
