package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"hash/fnv"
	"reflect"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"
	"go.laravel.com/validation"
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
// create page writes, and creates a record of them, under the request's
// tenant, between the resource's create hooks. A column that the form
// doesn't write takes its field's zero value, or the database's default when
// the model tags the field db:",default", as model.Create writes a record.
func (r *Resource[M, U]) Store(req *web.Request) (any, error) {
	record := new(M)
	written, err := r.validate(req, OperationCreate)
	if err != nil {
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
	written, err := r.validate(req, OperationEdit)
	if err != nil {
		return err
	}
	if r.beforeSave != nil {
		if err := r.beforeSave(req, record); err != nil {
			return err
		}
	}
	before := *record
	r.apply(record, written)
	values := db.Values{}
	for _, input := range written.inputs {
		values[input.Field.Column] = reflect.ValueOf(record).Elem().FieldByIndex(input.Field.Index).Interface()
	}
	if r.versionField != nil {
		field := reflect.ValueOf(record).Elem().FieldByIndex(r.versionField.Index)
		field.SetInt(field.Int() + 1)
		values[r.versionField.Column] = field.Interface()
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
}

// validate validates the request's input against the form's fields that
// operation writes, bound to a scratch record: a field that the form
// doesn't write, such as the ID or a column of no field, never reaches the
// record, whatever the request sends.
func (r *Resource[M, U]) validate(req *web.Request, operation Operation) (written, error) {
	scratch := reflect.ValueOf(new(M))
	var rules []validation.FieldRules
	var inputs []bind.Input
	for _, input := range r.inputs {
		if !input.Writes(operation) {
			continue
		}
		inputs = append(inputs, input)
		rules = append(rules, fieldRules{field: input.Field.In(scratch), rules: input.RulesOn(operation), label: strings.ToLower(input.Label)})
	}

	return written{scratch: scratch, inputs: inputs}, req.ValidateInto(scratch.Interface(), rules...)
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
	path, _ := ctx.Value(panelKey{}).(string)

	return path
}
