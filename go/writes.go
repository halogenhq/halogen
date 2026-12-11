package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"hash/fnv"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ConflictError is a save that another save overtook: the record changed
// since the version that the save carries, so the save wrote nothing. The
// edit page receives Conflict as its conflict flash, and its form merges the
// other save's values.
type ConflictError struct {
	Conflict schema.Conflict
}

// Error says that the record changed.
func (e *ConflictError) Error() string {
	return "halogen: the record changed since the version that the save carries"
}

// Store validates the request's input against the form's fields that the
// create page writes, and creates a record of them, with the values that
// the fields filled on create give, as MutateBeforeCreate changes them,
// under the request's tenant, between the resource's create hooks. A field
// that the request leaves out takes its default, and a column that the form
// doesn't write takes its field's zero value, or the database's default
// when the model tags the field db:",default", as model.Create writes a
// record. A create that links records through a belongs-to-many field runs
// in a transaction, with its hooks and its event, so that a link that fails
// creates nothing.
func (r *Resource[M, U]) Store(req *web.Request) (any, error) {
	if _, precognitive := precognitionOf(req); precognitive || !r.links() {
		return r.store(req)
	}

	return db.TransactionValue(req, func(ctx context.Context) (any, error) {
		return r.store(req.WithContext(ctx))
	})
}

// store creates a record of the request's input.
func (r *Resource[M, U]) store(req *web.Request) (any, error) {
	record := new(M)
	written, err := r.validate(req, OperationCreate, nil)
	if err != nil {
		return nil, err
	}
	if err := r.fillOnCreate(req, &written); err != nil {
		return nil, err
	}
	if r.mutateBeforeCreate != nil {
		data := r.formData(&written, OperationCreate)
		if err := r.mutateBeforeCreate(req, data); err != nil {
			return nil, err
		}
		if data.err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeCreate: %w", r.labels.Slug, data.err)
		}
		written.inputs = data.written
	}
	if r.beforeCreate != nil {
		if err := r.beforeCreate(req); err != nil {
			return nil, err
		}
	}
	r.apply(record, written)
	if tenant, ok := tenantOf(req); ok && r.ownerField != nil {
		if err := setField(reflect.ValueOf(record).Elem().FieldByIndex(r.ownerField.Index), tenant.key); err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's tenant's column: %w", r.labels.Slug, err)
		}
	}
	if r.relation != nil && r.relation.fill != nil {
		if err := r.relation.fill(record); err != nil {
			return nil, fmt.Errorf("halogen: the %s relation manager's foreign key: %w", r.labels.Slug, err)
		}
	}
	if err := model.Create(req, record); err != nil {
		return nil, err
	}
	if r.relation != nil && r.relation.created != nil {
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return nil, err
		}
		if err := r.relation.created(req, key); err != nil {
			return nil, err
		}
	}
	linkChanges, err := r.link(req, record, written, nil)
	if err != nil {
		return nil, err
	}
	if r.afterCreate != nil {
		if err := r.afterCreate(req, record); err != nil {
			return nil, err
		}
	}
	changes, err := r.changes(nil, record, written)
	if err != nil {
		return nil, err
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return nil, err
	}

	return record, event.Dispatch(req, RecordCreated{
		Panel:    panelOf(req),
		Resource: r.labels.Slug,
		Key:      key,
		Actor:    auth.ID(req),
		Changes:  append(changes, linkChanges...),
	})
}

// Update validates the request's input against the form's fields that the
// edit page writes, and writes them to record, as MutateBeforeSave changes
// them, between the resource's save hooks. A record whose form
// FormLockedFunc locks fails with a 409 and the reason before anything is
// validated. A save that carries the record's version, or of a form that
// FormLockedFunc may lock, runs in a transaction that reads the record again
// with its row locked, and checks it again: when another save changed it
// since, it writes nothing and fails with a *ConflictError, and when its
// form is locked now, with the 409. A save that links records through a
// belongs-to-many field, or whose tree select leaves the record out, runs
// in a transaction too, with its hooks and its event, so that a link that
// fails saves nothing and the rows that the tree's check reads stay locked
// until the save ends.
func (r *Resource[M, U]) Update(req *web.Request, record any) error {
	sent, ok, err := sentVersion(req)
	if err != nil {
		return err
	}
	if err := r.checkFormLock(req, record.(*M)); err != nil {
		return err
	}
	// Validating isn't saving, so a save since the page opened is no
	// conflict yet.
	_, precognitive := precognitionOf(req)
	checked := ok && !r.withoutVersionCheck && !precognitive
	locks := checked || r.formLocked != nil && !precognitive
	if !locks && (precognitive || !r.links() && !r.hasTree()) {
		return r.update(req, record.(*M))
	}

	return db.Transaction(req, func(ctx context.Context) error {
		req := req.WithContext(ctx)
		if !locks {
			return r.update(req, record.(*M))
		}
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return err
		}
		current, err := r.scoped(req).Where(r.keyColumn, "=", key).LockForUpdate().First(req)
		if err != nil {
			return err
		}
		if err := r.loadLinks(req, &current); err != nil {
			return err
		}
		// A save that came first may have taken the record out of the user's
		// reach, or locked its form.
		if err := r.Authorize(req, schema.RecordAbilityUpdate, &current); err != nil {
			return err
		}
		if err := r.checkFormLock(req, &current); err != nil {
			return err
		}
		if checked {
			theirs, err := r.editAttributes(&current)
			if err != nil {
				return err
			}
			version, err := r.versionOf(&current, theirs)
			if err != nil {
				return err
			}
			if version.String() != sent {
				access, err := bind.ResolveAccess(req, r.inputs)
				if err != nil {
					return err
				}
				access.Hide(theirs)
				return &ConflictError{Conflict: schema.Conflict{Theirs: theirs, Version: version}}
			}
		}
		*record.(*M) = current

		return r.update(req, record.(*M))
	})
}

// checkFormLock fails with a 409 and the reason that locks record's form,
// when FormLockedFunc locks it for the user on ctx.
func (r *Resource[M, U]) checkFormLock(ctx context.Context, record *M) error {
	reason, err := r.FormLocked(ctx, record)
	if err != nil {
		return err
	}
	if reason != "" {
		return web.Errorf(http.StatusConflict, "%s", reason)
	}

	return nil
}

// update writes the form's fields to record.
func (r *Resource[M, U]) update(req *web.Request, record *M) error {
	written, err := r.validate(req, OperationEdit, record)
	if err != nil {
		return err
	}
	if r.mutateBeforeSave != nil {
		data := r.formData(&written, OperationEdit)
		if err := r.mutateBeforeSave(req, data, record); err != nil {
			return err
		}
		if data.err != nil {
			return fmt.Errorf("halogen: the %s resource's MutateBeforeSave: %w", r.labels.Slug, data.err)
		}
		written.inputs = data.written
	}
	if r.beforeSave != nil {
		if err := r.beforeSave(req, record); err != nil {
			return err
		}
	}
	before := *record
	linkChanges, err := r.link(req, record, written, &before)
	if err != nil {
		return err
	}
	// Update writes the values that differ from record's fields, and reads
	// them back into record.
	values := db.Values{}
	for _, input := range written.inputs {
		values[input.Field.Column] = written.scratch.Elem().FieldByIndex(input.Field.Index).Interface()
	}
	switch {
	case r.versionField != nil:
		current := reflect.ValueOf(record).Elem().FieldByIndex(r.versionField.Index)
		next := reflect.New(current.Type()).Elem()
		next.SetInt(current.Int() + 1)
		values[r.versionField.Column] = next.Interface()
	case r.updatedAt != nil && len(linkChanges) > 0:
		// Update touches updated_at only when a column changes, and a save
		// that changes links alone must still move the version that
		// updated_at gives, or another save from the same version would
		// overwrite its links.
		values[r.updatedAt.Column] = date.Now(req).UTC().Truncate(db.From(req).TimePrecision())
	}
	if err := model.Update(req, record, values); err != nil {
		return err
	}
	if r.afterSave != nil {
		if err := r.afterSave(req, record); err != nil {
			return err
		}
	}
	changes, err := r.changes(&before, record, written)
	if err != nil {
		return err
	}
	changes = append(changes, linkChanges...)
	if len(changes) == 0 {
		return nil
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return err
	}

	return event.Dispatch(req, RecordUpdated{Panel: panelOf(req), Resource: r.labels.Slug, Key: key, Actor: auth.ID(req), Changes: changes})
}

// precognitive marks the resource's writes as ones that stop once a
// precognitive request's input is valid.
func (r *Resource[M, U]) precognitive() {}

// Delete deletes record between the resource's delete hooks, with its
// event before AfterDelete.
func (r *Resource[M, U]) Delete(ctx context.Context, record any) error {
	deleted := record.(*M)
	if r.beforeDelete != nil {
		if err := r.beforeDelete(ctx, deleted); err != nil {
			return err
		}
	}
	if err := model.Delete(ctx, deleted); err != nil {
		return err
	}
	key, err := model.RouteKey(deleted, r.keyColumn)
	if err != nil {
		return err
	}
	if err := event.Dispatch(ctx, RecordDeleted{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx)}); err != nil {
		return err
	}
	if r.afterDelete != nil {
		return r.afterDelete(ctx, deleted)
	}

	return nil
}

// formData returns written's values as the hooks that change them take
// them, which write each column that they set of the form's fields, but a
// belongs-to-many relationship's, whose links are the request's.
func (r *Resource[M, U]) formData(written *written, operation Operation) *FormData[M] {
	return newFormData(written.scratch.Interface().(*M), written.inputs, func(column string) (bind.Input, bool) {
		input, ok := r.input(column, operation)

		return input, ok && input.Link == nil
	})
}

// written is a form's input that passed its rules: the scratch record that
// the input bound to, and the fields that the operation writes from it.
type written struct {
	scratch reflect.Value
	inputs  []bind.Input
	links   []linked
}

// linked is a belongs-to-many relationship's field that a write links, with
// the keys that the request chose.
type linked struct {
	field string
	link  *bind.Link
	keys  []string
}

// links reports whether the form links records through a belongs-to-many
// field, or a relation manager's create attaches its record to the owner.
func (r *Resource[M, U]) links() bool {
	if r.relation != nil && r.relation.created != nil {
		return true
	}

	return slices.ContainsFunc(r.inputs, func(input bind.Input) bool { return input.Link != nil })
}

// hasTree reports whether the form has a tree select that leaves the record
// out, whose check reads the tree with its rows locked.
func (r *Resource[M, U]) hasTree() bool {
	return slices.ContainsFunc(r.inputs, func(input bind.Input) bool { return input.TreeNode != nil })
}

// link syncs record's belongs-to-many relationships to the keys that their
// fields chose, and loads them again. It returns the change of each field
// whose links it changed, for the write's event: the keys before, which
// before holds with its links as the save found them, or null on a create,
// which passes no before, and the keys after, each in the keys' order.
func (r *Resource[M, U]) link(ctx context.Context, record *M, written written, before *M) ([]FieldChange, error) {
	if len(written.links) == 0 {
		return nil, nil
	}
	old := schema.ResourceRecord{}
	if before != nil {
		var err error
		if old, err = r.editAttributes(before); err != nil {
			return nil, err
		}
	}
	changed := map[string]bool{}
	relations := make([]string, len(written.links))
	for i, linked := range written.links {
		keys, err := linked.link.Keys(linked.keys)
		if err != nil {
			return nil, err
		}
		synced, err := model.Sync(ctx, record, linked.link.Relation, keys)
		if err != nil {
			return nil, err
		}
		changed[linked.field] = before == nil || len(synced.Attached) > 0 || len(synced.Detached) > 0
		relations[i] = linked.link.Relation
	}
	if err := model.Load(ctx, record, relations...); err != nil {
		return nil, err
	}
	current, err := r.editAttributes(record)
	if err != nil {
		return nil, err
	}
	var changes []FieldChange
	for _, linked := range written.links {
		if !changed[linked.field] {
			continue
		}
		change := FieldChange{Field: linked.field, Old: jsontext.Value("null"), New: current[linked.field]}
		if before != nil {
			change.Old = old[linked.field]
		}
		changes = append(changes, change)
	}

	return changes, nil
}

// validate validates the request's input against the form's fields that
// operation writes, bound to a scratch record: a field that the form
// doesn't write, such as the ID or a column of no field, never reaches the
// record, whatever the request sends. A field that the user may not see or
// change, by its VisibleFor and EditableFor, submits nothing either. The
// fields' expressions are evaluated on the submitted values, as the browser
// evaluates them, over the values that the page starts with for the fields
// that the input leaves out: a create's defaults, and the edit page's
// record. A field that an expression hides or disables submits nothing,
// whatever the request carries for it, and one that an expression requires
// is required; expressions that never settle fail on their fields. A create
// writes the default of a field that the input leaves out, and an edit
// writes only the fields that the input holds, so that the record keeps the
// others. Once they pass, a select whose options follow other fields must
// choose one of the options of their values. A precognitive request
// validates the fields that it names alone.
func (r *Resource[M, U]) validate(req *web.Request, operation Operation, record *M) (written, error) {
	r.clean(req, operation)
	input, err := req.Bind[map[string]any]()
	if err != nil {
		return written{}, err
	}
	access, err := bind.ResolveAccess(req, r.inputs)
	if err != nil {
		return written{}, err
	}
	var stored schema.ResourceRecord
	if record != nil {
		if stored, err = wireRecord(record); err != nil {
			return written{}, err
		}
	}
	if operation == OperationEdit {
		locked, err := r.isDisabledFor(stored)
		if err != nil {
			return written{}, err
		}
		if locked {
			access = access.LockAll(r.inputs)
		}
	}
	var defaults map[int]jsontext.Value
	if operation == OperationCreate {
		if defaults, err = r.defaults(req, input); err != nil {
			return written{}, err
		}
	}
	values, err := r.startValues(input, operation, stored, defaults)
	if err != nil {
		return written{}, err
	}
	precognition, precognitive := precognitionOf(req)
	states, unsettled, settled := bind.ResolveStates(r.inputs, values, operation, access)
	if !settled {
		var invalid validation.Errors
		for _, column := range unsettled {
			if field, ok := r.input(column, operation); ok && (!precognitive || precognition.validates(column)) {
				invalid.Add(column, fmt.Sprintf("The %s field's expressions never settle.", field.AttributeIn(req)))
			}
		}
		return written{}, &web.InputError{Fields: invalid}
	}

	wire := wireOf(r.inputs, operation)
	var rules []validation.FieldRules
	var inputs, defaulted []int
	var validated []bind.Input
	for i, field := range r.inputs {
		column := field.Field.Column
		if !field.Writes(operation) || access.IsLocked(column) || states.IsExcluded(column) {
			continue
		}
		if precognitive && !precognition.validates(column) {
			continue
		}
		validated = append(validated, field)
		_, sent := input[column]
		if _, ok := defaults[i]; ok {
			defaulted = append(defaulted, i)
			continue
		}
		own := slices.Clone(field.RulesOn(operation, states.IsRequired(column)))
		if field.Unique {
			own = append(own, r.unique(req, field, record))
		}
		rule, err := r.chosen(req, field, record)
		if err != nil {
			return written{}, err
		}
		if rule != nil {
			own = append(own, rule)
		}
		for _, extra := range r.columnRules[column] {
			rules, err := extra(req, record)
			if err != nil {
				return written{}, err
			}
			own = append(own, rules...)
		}
		rules = append(rules, fieldRules{field: wire.Elem().Field(i).Addr().Interface(), rules: withMessages(own, field.Messages), label: field.AttributeIn(req)})
		if sent || operation == OperationCreate {
			inputs = append(inputs, i)
		}
	}
	if err := req.ValidateInto(wire.Interface(), rules...); err != nil {
		// The binder reports a value of the wrong type whatever the rules,
		// and binds every field, which the rules of the named fields may
		// read.
		if err = precognition.failuresOf(err); err != nil {
			return written{}, err
		}
	}
	if err := r.checkDependentOptions(req, validated, input, stored); err != nil {
		return written{}, err
	}
	if precognitive {
		return written{}, errPrecognitionValid
	}
	if err := checkCurrentPasswords(req, validated, input); err != nil {
		return written{}, err
	}
	for _, i := range defaulted {
		if err := json.Unmarshal(defaults[i], wire.Elem().Field(i).Addr().Interface()); err != nil {
			return written{}, fmt.Errorf("halogen: the default of the %s resource's %s field: %w", r.labels.Slug, r.inputs[i].Field.Column, err)
		}
		inputs = append(inputs, i)
	}
	result := written{scratch: reflect.ValueOf(new(M))}
	for _, i := range inputs {
		field, value := r.inputs[i], wire.Elem().Field(i)
		column := result.scratch.Elem().FieldByIndex(field.Field.Index)
		switch {
		case field.CurrentPassword:
			continue
		case field.Link != nil:
			result.links = append(result.links, linked{field: field.Field.Column, link: field.Link, keys: value.Interface().([]string)})
			continue
		case field.Dehydrate != nil:
			if err := field.Dehydrate(value, column); err != nil {
				return written{}, fmt.Errorf("halogen: the %s resource's %s field: %w", r.labels.Slug, field.Field.Column, err)
			}
		default:
			column.Set(value)
		}
		result.inputs = append(result.inputs, field)
	}

	return result, nil
}

// currentPasswordLimit is how many current passwords a user may try a
// minute in a panel.
var currentPasswordLimit = rate.PerMinute(5)

// checkCurrentPasswords checks each filled field of fields that takes the
// user's current password against their hash, five tries a minute under
// the user's counter in the panel, and fails on the field of a wrong one. A
// user over the limit gets the limit's error, whose page answers with a
// toast.
func checkCurrentPasswords(req *web.Request, fields []bind.Input, input map[string]any) error {
	var invalid validation.Errors
	for _, field := range fields {
		password, _ := input[field.Field.Column].(string)
		if !field.CurrentPassword || password == "" {
			continue
		}
		if _, err := rate.Attempt(req, "halogen.password:"+panelOf(req)+"|"+auth.ID(req), currentPasswordLimit); err != nil {
			return err
		}
		if !auth.CheckPassword(req, password) {
			// Laravel for Go's wording of its own current password rule.
			invalid.Add(field.Field.Column, "The password is incorrect.")
		}
	}
	if len(invalid) == 0 {
		return nil
	}

	return &web.InputError{Fields: invalid}
}

// wireOf returns a scratch value that a request's input binds to: a struct
// of a field per input, of the type that the input's value binds to, under
// its column's name, or under none for an input that operation doesn't
// write, since another input of its column may write it there.
func wireOf(inputs []bind.Input, operation Operation) reflect.Value {
	fields := make([]reflect.StructField, len(inputs))
	for i, input := range inputs {
		name := "-"
		if input.Writes(operation) {
			name = input.Field.Column
		}
		fields[i] = reflect.StructField{
			Name: "F" + strconv.Itoa(i),
			Type: input.WireType(),
			Tag:  reflect.StructTag(`json:"` + name + `"`),
		}
	}

	return reflect.New(reflect.StructOf(fields))
}

// clean has req clean the values of the fields that operation's page
// writes, as each field cleans its text, before anything reads them: a
// field's value, or each item of a list's, as a tags input's.
func (r *Resource[M, U]) clean(req *web.Request, operation Operation) {
	cleaners := map[string]func(context.Context, any) any{}
	for _, input := range r.inputs {
		if input.Clean != nil && input.Writes(operation) {
			cleaners[input.Field.Column] = input.Clean
		}
	}
	if len(cleaners) == 0 {
		return
	}
	req.Transform(func(key string, value any) any {
		column, _, _ := strings.Cut(key, ".")
		if clean, ok := cleaners[column]; ok {
			return clean(req, value)
		}

		return value
	})
}

// input returns the form's field of column that operation writes, or else
// its first field of column.
func (r *Resource[M, U]) input(column string, operation Operation) (bind.Input, bool) {
	found, ok := bind.Input{}, false
	for _, field := range r.inputs {
		if field.Field.Column != column {
			continue
		}
		if field.Writes(operation) {
			return field, true
		}
		if !ok {
			found, ok = field, true
		}
	}

	return found, ok
}

// checkDependentOptions checks that each select whose options follow other
// fields, of those that the request validates, chooses among the options of
// their values: each one's value in the input, or else on an edit, in
// stored, the record as it is, so that a parent that the input leaves out
// keeps the record's. A multiple select's every value is one of them. A
// select that chooses nothing isn't checked, and neither is an edit that
// keeps both the select's values and its parents'.
func (r *Resource[M, U]) checkDependentOptions(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	current := func(column string) (any, bool) {
		if value, ok := input[column]; ok {
			return value, true
		}
		var value any
		if start, ok := stored[column]; ok && json.Unmarshal(start, &value) == nil {
			return value, true
		}
		return nil, false
	}
	kept := func(column string) bool {
		value, sent := input[column]
		if !sent {
			return true
		}
		var was any
		start, ok := stored[column]
		return ok && json.Unmarshal(start, &was) == nil && slices.Equal(optionValues(was), optionValues(value))
	}
	var invalid validation.Errors
	for _, field := range inputs {
		if field.Options == nil || field.Related != nil || len(field.Parents) == 0 {
			continue
		}
		value, _ := current(field.Field.Column)
		chosen := optionValues(value)
		if len(chosen) == 0 {
			continue
		}
		parents := make([]string, len(field.Parents))
		keeps := stored != nil && kept(field.Field.Column)
		for i, parent := range field.Parents {
			if value, ok := current(parent); ok {
				parents[i] = optionText(value)
			}
			keeps = keeps && kept(parent)
		}
		if keeps {
			continue
		}
		options, err := field.Options(ctx, bind.OptionsQuery{Parents: parents})
		if err != nil {
			return err
		}
		offered := func(value string) bool {
			return slices.ContainsFunc(options, func(option schema.SelectOption) bool { return option.Value == value })
		}
		if slices.ContainsFunc(chosen, func(value string) bool { return !offered(value) }) {
			message := "The selected :attribute is invalid."
			if custom, ok := field.Messages["in"]; ok {
				message = custom
			}
			invalid.Add(field.Field.Column, strings.ReplaceAll(message, ":attribute", field.AttributeIn(ctx)))
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

// optionValues returns the values of the options that a submitted value
// chooses: each of a multiple select's list, or a select's one, or none.
func optionValues(value any) []string {
	list, ok := value.([]any)
	if !ok {
		list = []any{value}
	}
	var values []string
	for _, item := range list {
		if text := optionText(item); text != "" {
			values = append(values, text)
		}
	}

	return values
}

// optionText returns a submitted value as an option's value, which is text,
// or "" for none.
func optionText(value any) string {
	switch value := value.(type) {
	case nil:
		return ""
	case string:
		return value
	case float64:
		return strconv.FormatFloat(value, 'f', -1, 64)
	default:
		return fmt.Sprint(value)
	}
}

// withMessages returns rules with the messages that replace those of their
// failures, by the rule's name, or rules as they are without any.
func withMessages(rules []validation.Rule, messages map[string]string) []validation.Rule {
	if len(messages) == 0 {
		return rules
	}
	wrapped := make([]validation.Rule, len(rules))
	for i, inner := range rules {
		switch inner := inner.(type) {
		case rule.EachRule:
			// The messages are the field's own, not its items'.
			wrapped[i] = inner
		case interface{ UnwrapRules() []validation.Rule }:
			wrapped[i] = rule.When(true, withMessages(inner.UnwrapRules(), messages)...)
		default:
			wrapped[i] = messageRule{inner: inner, messages: messages}
		}
	}

	return wrapped
}

// messageRule is a rule whose failure takes the message that messages give
// its rule's name, keeping what the validator reads of the rule itself.
type messageRule struct {
	inner    validation.Rule
	messages map[string]string
}

// Validate runs the inner rule and replaces its failure's message.
func (m messageRule) Validate(ctx context.Context, field validation.Field) error {
	err := m.inner.Validate(ctx, field)
	failure, ok := errors.AsType[*validation.Failure](err)
	if !ok {
		return err
	}
	message, ok := m.messages[failure.Rule]
	if !ok {
		return err
	}
	replaced := *failure
	replaced.Message = message

	return &replaced
}

// ResolveField resolves the fields that the inner rule names by pointer.
func (m messageRule) ResolveField(resolve func(ptr any) string) validation.Rule {
	if resolver, ok := m.inner.(interface {
		ResolveField(resolve func(any) string) validation.Rule
	}); ok {
		m.inner = resolver.ResolveField(resolve)
	}

	return m
}

// Implicit reports whether the inner rule runs on an absent or empty value.
func (m messageRule) Implicit() bool {
	implicit, ok := m.inner.(interface{ Implicit() bool })

	return ok && implicit.Implicit()
}

// Bail reports whether the inner rule stops the field's other rules when it
// fails.
func (m messageRule) Bail() bool {
	bail, ok := m.inner.(interface{ Bail() bool })

	return ok && bail.Bail()
}

// unique returns the rule that no other record of the resource's holds the
// value of field's column: of the request's tenant's records, under a
// tenant, as two titles may each have a tag of the same name, and of those
// that the field's UniqueWhere keeps.
func (r *Resource[M, U]) unique(ctx context.Context, field bind.Input, record *M) model.UniqueRule[M] {
	unique := model.Unique[M](field.Field.Column).Ignore(record)
	if tenant, ok := tenantOf(ctx); ok && r.ownerField != nil {
		unique = unique.Where(r.ownerField.Column, tenant.key)
	}
	if scope, ok := field.UniqueWhere.(func(*model.Builder[M]) *model.Builder[M]); ok {
		unique = unique.WhereGroup(scope)
	}

	return unique
}

// chosen returns the rule of a relationship select's value, or nil for
// another field: one of the records that the related model's resource in
// the panel lets the user reach, as the select's options are, or the value
// that record holds, or else, in a panel without that resource, a record of
// the related model. A tree select that leaves the record out refuses the
// record and every record under it too.
func (r *Resource[M, U]) chosen(ctx context.Context, field bind.Input, record *M) (validation.Rule, error) {
	if field.Related == nil || field.Exists == nil {
		return nil, nil
	}
	var related scopedResource
	if panel, ok := ctx.Value(panelKey{}).(requestPanel); ok {
		related, _ = panel.resourceOf(field.Related)
	}
	if related == nil && field.Holds == nil {
		return field.Exists, nil
	}
	if field.Link != nil {
		rule := chosenKeysRule{related: related, holds: field.Holds, link: field.Link}
		if record != nil {
			if attributes, err := r.editAttributes(record); err == nil {
				_ = json.Unmarshal(attributes[field.Field.Column], &rule.linked)
			}
		}
		return rule, nil
	}
	rule := chosenRule{related: related, holds: field.Holds}
	if record != nil {
		rule.stored = keyText(reflect.ValueOf(record).Elem().FieldByIndex(field.Field.Index))
		if field.TreeNode != nil {
			key, err := model.RouteKey(record, r.keyColumn)
			if err != nil {
				return nil, err
			}
			rule.tree, rule.record = field.TreeNode, keyText(reflect.ValueOf(key))
		}
	}

	return rule, nil
}

// chosenRule is a relationship select's rule in a panel with the related
// model's resource, or for a select that narrows its options: the value is
// the one that the record holds, stored, or a record of the resource's
// scope, for a user whom it lets list them, that the select's function
// keeps. A tree select that leaves the record out, whose key is record,
// reads the tree through tree, and refuses the record and any record under
// it.
type chosenRule struct {
	related scopedResource
	holds   func(ctx context.Context, base any, keys []any) (bool, error)
	stored  string
	tree    func(ctx context.Context, key any) (any, bool, error)
	record  string
}

// Validate fails with the exists rule's message on a record that the user
// may not choose.
func (c chosenRule) Validate(ctx context.Context, field validation.Field) error {
	key, ok := field.Bound()
	if !ok || c.stored != "" && fmt.Sprint(key) == c.stored {
		return nil
	}
	allowed, err := reaches(ctx, c.related, c.holds, []any{key})
	if err != nil {
		return err
	}
	if allowed && c.tree != nil {
		nested, err := nestsUnder(ctx, c.tree, key, c.record)
		if err != nil {
			return err
		}
		allowed = !nested
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

// treeLimit is how far up a tree a save reads at most: as many records as a
// tree select offers.
const treeLimit = 1000

// nestsUnder reports whether the record whose key is key is record, or sits
// under it at any depth, reading up the tree from key through node, each
// record with its row locked, so that a save that moves one of them at the
// same time waits for the save's transaction, and two saves can't close a
// loop between them.
func nestsUnder(ctx context.Context, node func(ctx context.Context, key any) (any, bool, error), key any, record string) (bool, error) {
	seen := map[string]bool{}
	for key != nil && len(seen) < treeLimit {
		text := keyText(reflect.ValueOf(key))
		if text == record {
			return true, nil
		}
		if text == "" || seen[text] {
			return false, nil
		}
		seen[text] = true
		parent, found, err := node(ctx, key)
		if err != nil || !found {
			return false, err
		}
		key = parent
	}

	return false, nil
}

// reaches reports whether the user on ctx may choose each of keys, which
// are distinct: records of related's scope, for a user whom it lets list
// them, that holds keeps, when they are set.
func reaches(ctx context.Context, related scopedResource, holds func(ctx context.Context, base any, keys []any) (bool, error), keys []any) (bool, error) {
	var base any
	if related != nil {
		allowed, err := isAllowed(related.AuthorizeViewAny(ctx))
		if err != nil || !allowed {
			return false, err
		}
		base = related.scopedQuery(ctx)
	}
	if holds != nil {
		return holds(ctx, base, keys)
	}

	return related.holdsAll(ctx, keys)
}

// chosenKeysRule is a belongs-to-many field's rule in a panel with the
// related model's resource, or for a select that narrows its options: each
// key that the record doesn't link yet is a record of the resource's scope,
// for a user whom it lets list them, that the select's function keeps.
type chosenKeysRule struct {
	related scopedResource
	holds   func(ctx context.Context, base any, keys []any) (bool, error)
	link    *bind.Link
	linked  []string
}

// Validate fails with the exists rule's message when a key that the record
// doesn't link yet is out of the user's reach.
func (c chosenKeysRule) Validate(ctx context.Context, field validation.Field) error {
	bound, _ := field.Bound()
	keys, _ := bound.([]string)
	var added []string
	for _, key := range keys {
		if !slices.Contains(c.linked, key) && !slices.Contains(added, key) {
			added = append(added, key)
		}
	}
	if len(added) == 0 {
		return nil
	}
	typed, err := c.link.Keys(added)
	if err != nil {
		return &validation.Failure{Rule: "exists"}
	}
	allowed, err := reaches(ctx, c.related, c.holds, typed)
	if err != nil {
		return err
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

// keyText returns a key column's value as text, or "" for none.
func keyText(value reflect.Value) string {
	if value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return ""
		}
		value = value.Elem()
	}

	return fmt.Sprint(value.Interface())
}

// defaults returns the defaults of a create's fields that input leaves out,
// by the fields' places in the form: each one's Default, or what its
// DefaultFunc gives the request.
func (r *Resource[M, U]) defaults(ctx context.Context, input map[string]any) (map[int]jsontext.Value, error) {
	defaults := map[int]jsontext.Value{}
	for i, field := range r.inputs {
		if _, sent := input[field.Field.Column]; sent {
			continue
		}
		switch {
		case field.DefaultFunc != nil:
			value, err := field.DefaultFunc(ctx)
			if err != nil {
				return nil, err
			}
			defaults[i] = value
		case field.Default != nil:
			defaults[i] = field.Default
		}
	}

	return defaults, nil
}

// startValues returns the values that the fields' expressions read: the
// input, and for each field that it leaves out, the value that the page
// starts with, its default of defaults on create, and stored's, the
// record's, on edit.
func (r *Resource[M, U]) startValues(input map[string]any, operation Operation, stored schema.ResourceRecord, defaults map[int]jsontext.Value) (map[string]any, error) {
	values := maps.Clone(input)
	for i, field := range r.inputs {
		column := field.Field.Column
		if _, sent := values[column]; sent {
			continue
		}
		start := defaults[i]
		if operation != OperationCreate {
			start = stored[column]
			if field.Format != nil {
				formatted, err := field.Format(start)
				if err != nil {
					return nil, err
				}
				start = formatted
			}
		}
		if start == nil {
			continue
		}
		var value any
		if err := json.Unmarshal(start, &value); err != nil {
			return nil, err
		}
		values[column] = value
	}

	return values, nil
}

// fillOnCreate sets the fields that fill their value on create to what
// their functions give for the request's user, whatever the request sends,
// and adds them to what the create writes.
func (r *Resource[M, U]) fillOnCreate(ctx context.Context, written *written) error {
	for _, field := range r.inputs {
		if field.FillOnCreate == nil {
			continue
		}
		value, err := field.FillOnCreate(ctx)
		if err != nil {
			return err
		}
		target := written.scratch.Elem().FieldByIndex(field.Field.Index)
		filled := reflect.ValueOf(value)
		if !filled.IsValid() {
			target.SetZero()
		} else {
			target.Set(filled)
		}
		written.inputs = append(written.inputs, field)
	}

	return nil
}

// apply sets record's fields that the form wrote.
func (r *Resource[M, U]) apply(record *M, written written) {
	target := reflect.ValueOf(record).Elem()
	for _, input := range written.inputs {
		target.FieldByIndex(input.Field.Index).Set(written.scratch.Elem().FieldByIndex(input.Field.Index))
	}
}

// changes returns the changes that a write made to the form's fields that it
// wrote, from before, or from nothing for a create, to after: each field as
// the record's JSON writes it, and a column that the JSON leaves out, such as
// a password's hash, masked.
func (r *Resource[M, U]) changes(before, after *M, written written) ([]FieldChange, error) {
	old := schema.ResourceRecord{}
	if before != nil {
		var err error
		if old, err = wireRecord(before); err != nil {
			return nil, err
		}
	}
	current, err := wireRecord(after)
	if err != nil {
		return nil, err
	}
	var changes []FieldChange
	for _, input := range written.inputs {
		column := input.Field.Column
		change := FieldChange{Field: column, Old: jsontext.Value("null"), New: masked}
		if value, ok := current[column]; ok {
			change.New = value
		}
		if before != nil {
			change.Old = masked
			if value, ok := old[column]; ok {
				change.Old = value
			}
			if sameJSON(change.Old, change.New) {
				continue
			}
		}
		changes = append(changes, change)
	}

	return changes, nil
}

// sameJSON reports whether two JSON values are the same value.
func sameJSON(a, b jsontext.Value) bool {
	var x, y any
	if json.Unmarshal(a, &x) != nil || json.Unmarshal(b, &y) != nil {
		return false
	}

	return reflect.DeepEqual(x, y)
}

// versionOf returns record's version: its version column's value, or its
// updated_at, or else a hash of attributes, the record as its edit page
// receives it.
func (r *Resource[M, U]) versionOf(record *M, attributes schema.ResourceRecord) (schema.RecordVersion, error) {
	fields := reflect.ValueOf(record).Elem()
	if r.versionField != nil {
		return schema.IntVersion(fields.FieldByIndex(r.versionField.Index).Int()), nil
	}
	if r.updatedAt != nil {
		encoded, err := json.Marshal(fields.FieldByIndex(r.updatedAt.Index).Interface())
		if err != nil {
			return schema.RecordVersion{}, err
		}
		var stamp string
		if json.Unmarshal(encoded, &stamp) == nil && stamp != "" {
			return schema.StringVersion(stamp), nil
		}
	}
	encoded, err := json.Marshal(attributes, json.Deterministic(true))
	if err != nil {
		return schema.RecordVersion{}, err
	}
	hash := fnv.New64a()
	hash.Write(encoded)

	return schema.StringVersion(fmt.Sprintf("%016x", hash.Sum64())), nil
}

// sentVersion returns the version that the request's input carries, as
// text, if it carries one.
func sentVersion(req *web.Request) (string, bool, error) {
	input, err := req.Bind[struct {
		Version any `json:"version"`
	}]()
	if err != nil {
		return "", false, err
	}
	switch version := input.Version.(type) {
	case string:
		return version, true, nil
	case float64:
		return strconv.FormatFloat(version, 'f', -1, 64), true, nil
	case nil:
		return "", false, nil
	default:
		return fmt.Sprint(version), true, nil
	}
}

// setField sets field to value, converted to the field's type, through a
// pointer for a nullable column.
func setField(field reflect.Value, value any) error {
	v := reflect.ValueOf(value)
	target := field.Type()
	if target.Kind() == reflect.Pointer {
		target = target.Elem()
	}
	if !v.Type().ConvertibleTo(target) {
		return fmt.Errorf("a %s doesn't hold the tenant's key, a %s", field.Type(), v.Type())
	}
	converted := v.Convert(target)
	if field.Kind() == reflect.Pointer {
		pointer := reflect.New(target)
		pointer.Elem().Set(converted)
		converted = pointer
	}
	field.Set(converted)

	return nil
}

// fieldRules are a form field's validation rules, as Laravel's validator
// takes them.
type fieldRules struct {
	field any
	rules []validation.Rule
	label string
}

// FieldSpec returns the field's pointer, rules and label.
func (f fieldRules) FieldSpec() (ptr any, rules []validation.Rule, label, invalid string) {
	return f.field, f.rules, f.label, ""
}

// panelOf returns the path of the panel that ctx's request is for.
func panelOf(ctx context.Context) string {
	if panel, ok := ctx.Value(panelKey{}).(requestPanel); ok {
		return panel.panelPath()
	}

	return ""
}
