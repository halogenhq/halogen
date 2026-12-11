package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"hash/fnv"
	"maps"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"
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
// the fields filled on create give, under the request's tenant, between the
// resource's create hooks. A field that the request leaves out takes its
// default, and a column that the form doesn't write takes its field's zero
// value, or the database's default when the model tags the field
// db:",default", as model.Create writes a record.
func (r *Resource[M, U]) Store(req *web.Request) (any, error) {
	record := new(M)
	written, err := r.validate(req, OperationCreate, nil)
	if err != nil {
		return nil, err
	}
	if err := r.fillOnCreate(req, &written); err != nil {
		return nil, err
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
	if err := model.Create(req, record); err != nil {
		return nil, err
	}
	if err := link(req, record, written); err != nil {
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

	return record, event.Dispatch(req, RecordCreated{Panel: panelOf(req), Resource: r.labels.Slug, Key: key, Actor: auth.ID(req), Changes: changes})
}

// Update validates the request's input against the form's fields that the
// edit page writes, and writes them to record, between the resource's save
// hooks. A save that carries the record's version runs in a transaction that
// locks the record: when another save changed it since, it writes nothing
// and fails with a *ConflictError.
func (r *Resource[M, U]) Update(req *web.Request, record any) error {
	sent, ok, err := sentVersion(req)
	if err != nil {
		return err
	}
	if !ok || r.withoutVersionCheck {
		return r.update(req, record.(*M))
	}

	return db.Transaction(req, func(ctx context.Context) error {
		req := req.WithContext(ctx)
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
		// reach.
		if err := r.Authorize(req, schema.RecordAbilityUpdate, &current); err != nil {
			return err
		}
		theirs, err := r.editAttributes(&current)
		if err != nil {
			return err
		}
		version, err := r.versionOf(&current, theirs)
		if err != nil {
			return err
		}
		if version.String() != sent {
			return &ConflictError{Conflict: schema.Conflict{Theirs: theirs, Version: version}}
		}
		*record.(*M) = current

		return r.update(req, record.(*M))
	})
}

// update writes the form's fields to record.
func (r *Resource[M, U]) update(req *web.Request, record *M) error {
	written, err := r.validate(req, OperationEdit, record)
	if err != nil {
		return err
	}
	if r.beforeSave != nil {
		if err := r.beforeSave(req, record); err != nil {
			return err
		}
	}
	before := *record
	// Update writes the values that differ from record's fields, and reads
	// them back into record.
	values := db.Values{}
	for _, input := range written.inputs {
		values[input.Field.Column] = written.scratch.Elem().FieldByIndex(input.Field.Index).Interface()
	}
	if r.versionField != nil {
		current := reflect.ValueOf(record).Elem().FieldByIndex(r.versionField.Index)
		next := reflect.New(current.Type()).Elem()
		next.SetInt(current.Int() + 1)
		values[r.versionField.Column] = next.Interface()
	}
	if err := model.Update(req, record, values); err != nil {
		return err
	}
	if err := link(req, record, written); err != nil {
		return err
	}
	if r.afterSave != nil {
		if err := r.afterSave(req, record); err != nil {
			return err
		}
	}
	changes, err := r.changes(&before, record, written)
	if err != nil || len(changes) == 0 {
		return err
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return err
	}

	return event.Dispatch(req, RecordUpdated{Panel: panelOf(req), Resource: r.labels.Slug, Key: key, Actor: auth.ID(req), Changes: changes})
}

// Delete deletes record.
func (r *Resource[M, U]) Delete(ctx context.Context, record any) error {
	if err := model.Delete(ctx, record.(*M)); err != nil {
		return err
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return err
	}

	return event.Dispatch(ctx, RecordDeleted{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx)})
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
	link *bind.Link
	keys []string
}

// link syncs record's belongs-to-many relationships to the keys that their
// fields chose.
func link[M any](ctx context.Context, record *M, written written) error {
	for _, linked := range written.links {
		keys, err := linked.link.Keys(linked.keys)
		if err != nil {
			return err
		}
		if _, err := model.Sync(ctx, record, linked.link.Relation, keys); err != nil {
			return err
		}
	}

	return nil
}

// validate validates the request's input against the form's fields that
// operation writes, bound to a scratch record: a field that the form
// doesn't write, such as the ID or a column of no field, never reaches the
// record, whatever the request sends. The fields' expressions are evaluated
// on the submitted values, as the browser evaluates them, over the values
// that the page starts with for the fields that the input leaves out: a
// create's defaults, and the edit page's record. A field that an expression
// hides or disables submits nothing, whatever the request carries for it,
// and one that an expression requires is required; expressions that never
// settle fail on their fields. A create writes the default of a field that
// the input leaves out, and an edit writes only the fields that the input
// holds, so that the record keeps the others.
func (r *Resource[M, U]) validate(req *web.Request, operation Operation, record *M) (written, error) {
	input, err := req.Bind[map[string]any]()
	if err != nil {
		return written{}, err
	}
	values, err := r.startValues(input, operation, record)
	if err != nil {
		return written{}, err
	}
	states, unsettled, settled := bind.ResolveStates(r.inputs, values, operation)
	if !settled {
		var invalid validation.Errors
		for _, column := range unsettled {
			for _, field := range r.inputs {
				if field.Field.Column == column {
					invalid.Add(column, fmt.Sprintf("The %s field's expressions never settle.", strings.ToLower(field.Label)))
				}
			}
		}
		return written{}, &web.InputError{Fields: invalid}
	}

	wire := wireOf(r.inputs)
	var rules []validation.FieldRules
	var inputs, defaulted []int
	for i, field := range r.inputs {
		column := field.Field.Column
		if states.IsExcluded(column) {
			continue
		}
		_, sent := input[column]
		if !sent && operation == OperationCreate && field.Default != nil {
			defaulted = append(defaulted, i)
			continue
		}
		own := field.RulesOn(operation)
		if states.IsRequired(column) && !slices.Contains(field.RequiredOn, operation) {
			own = append([]validation.Rule{rule.Required}, own...)
		}
		if field.Unique {
			own = append(slices.Clone(own), r.unique(req, column, record))
		}
		if rule := r.chosen(req, field, record); rule != nil {
			own = append(slices.Clone(own), rule)
		}
		rules = append(rules, fieldRules{field: wire.Elem().Field(i).Addr().Interface(), rules: own, label: strings.ToLower(field.Label)})
		if sent || operation == OperationCreate {
			inputs = append(inputs, i)
		}
	}
	if err := req.ValidateInto(wire.Interface(), rules...); err != nil {
		return written{}, err
	}
	for _, i := range defaulted {
		field := r.inputs[i]
		if err := json.Unmarshal(field.Default, wire.Elem().Field(i).Addr().Interface()); err != nil {
			return written{}, fmt.Errorf("halogen: the default of the %s resource's %s field: %w", r.labels.Slug, field.Field.Column, err)
		}
		inputs = append(inputs, i)
	}
	result := written{scratch: reflect.ValueOf(new(M))}
	for _, i := range inputs {
		field, value := r.inputs[i], wire.Elem().Field(i)
		column := result.scratch.Elem().FieldByIndex(field.Field.Index)
		switch {
		case field.Link != nil:
			result.links = append(result.links, linked{link: field.Link, keys: value.Interface().([]string)})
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

// wireOf returns a scratch value that a request's input binds to: a struct
// of a field per input, of the type that the input's value binds to, under
// its column's name.
func wireOf(inputs []bind.Input) reflect.Value {
	fields := make([]reflect.StructField, len(inputs))
	for i, input := range inputs {
		fields[i] = reflect.StructField{
			Name: "F" + strconv.Itoa(i),
			Type: input.WireType(),
			Tag:  reflect.StructTag(`json:"` + input.Field.Column + `"`),
		}
	}

	return reflect.New(reflect.StructOf(fields))
}

// unique returns the rule that no other record of the resource's holds the
// value of column: of the request's tenant's records, under a tenant, as
// two titles may each have a tag of the same name.
func (r *Resource[M, U]) unique(ctx context.Context, column string, record *M) model.UniqueRule[M] {
	unique := model.Unique[M](column).Ignore(record)
	if tenant, ok := tenantOf(ctx); ok && r.ownerField != nil {
		unique = unique.Where(r.ownerField.Column, tenant.key)
	}

	return unique
}

// chosen returns the rule of a relationship select's value, or nil for
// another field: one of the records that the related model's resource in
// the panel lets the user reach, as the select's options are, or the value
// that record holds, or else, in a panel without that resource, a record of
// the related model.
func (r *Resource[M, U]) chosen(ctx context.Context, field bind.Input, record *M) validation.Rule {
	if field.Related == nil || field.Exists == nil {
		return nil
	}
	panel, ok := ctx.Value(panelKey{}).(requestPanel)
	if !ok {
		return field.Exists
	}
	related, ok := panel.resourceOf(field.Related)
	if !ok {
		return field.Exists
	}
	if field.Link != nil {
		rule := chosenKeysRule{related: related, link: field.Link}
		if record != nil {
			if attributes, err := r.editAttributes(record); err == nil {
				_ = json.Unmarshal(attributes[field.Field.Column], &rule.linked)
			}
		}
		return rule
	}
	rule := chosenRule{related: related}
	if record != nil {
		rule.stored = keyText(reflect.ValueOf(record).Elem().FieldByIndex(field.Field.Index))
	}

	return rule
}

// chosenRule is a relationship select's rule in a panel with the related
// model's resource: the value is the one that the record holds, stored, or
// a record of the resource's scope, for a user whom it lets list them.
type chosenRule struct {
	related scopedResource
	stored  string
}

// Validate fails with the exists rule's message on a record that the user
// may not choose.
func (c chosenRule) Validate(ctx context.Context, field validation.Field) error {
	key, ok := field.Bound()
	if !ok || c.stored != "" && fmt.Sprint(key) == c.stored {
		return nil
	}
	allowed, err := isAllowed(c.related.AuthorizeViewAny(ctx))
	if err != nil {
		return err
	}
	if allowed {
		if allowed, err = c.related.holds(ctx, key); err != nil {
			return err
		}
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

// chosenKeysRule is a belongs-to-many field's rule in a panel with the
// related model's resource: each key that the record doesn't link yet is a
// record of the resource's scope, for a user whom it lets list them.
type chosenKeysRule struct {
	related scopedResource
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
	allowed, err := isAllowed(c.related.AuthorizeViewAny(ctx))
	if err != nil || !allowed {
		if err == nil {
			err = &validation.Failure{Rule: "exists"}
		}
		return err
	}
	typed, err := c.link.Keys(added)
	if err != nil {
		return &validation.Failure{Rule: "exists"}
	}
	if allowed, err = c.related.holdsAll(ctx, typed); err != nil {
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

// startValues returns the values that the fields' expressions read: the
// input, and for each field that it leaves out, the value that the page
// starts with, its default on create, and the record's on edit.
func (r *Resource[M, U]) startValues(input map[string]any, operation Operation, record *M) (map[string]any, error) {
	values := maps.Clone(input)
	var stored schema.ResourceRecord
	if record != nil {
		var err error
		if stored, err = wireRecord(record); err != nil {
			return nil, err
		}
	}
	for _, field := range r.inputs {
		column := field.Field.Column
		if _, sent := values[column]; sent {
			continue
		}
		start := field.Default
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
