// Package bind resolves the field pointers that Halogen's builders take, such
// as &p.Name in form.NewTextInput(&p.Name), to the model's columns. A
// resource hands its form and table functions a probe, a zero value of its
// model, and at boot each pointer into the probe is matched against the
// columns that db.Fields reads from the model's type, as Laravel Go's own
// validation resolves rule.Field's pointers by address.
package bind

import (
	"context"
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

// RecordOnPage keys the record being edited by a record page on the request context.
type RecordOnPage struct{}

// TypeName returns the name that t's declaration states, without the type
// arguments of an instance of a generic type: CheckLink for
// CheckLink[models.User], whose Name holds its arguments' package paths.
func TypeName(t reflect.Type) string {
	name, _, _ := strings.Cut(t.Name(), "[")

	return name
}

// Field is a model's column that a builder named by a pointer into the probe.
type Field struct {
	// Column is the column's name, which is also the field's name on the
	// wire: a record's attributes keep their column names.
	Column string
	// Index is the field's index path in the model, for
	// [reflect.Value.FieldByIndex] on a record.
	Index []int
	// Type is the field's Go type.
	Type reflect.Type
	// Extra is whether the field is one of the form's extra input, the struct
	// beside the model that its hooks receive: Index is then a path in that
	// struct, and no record holds the field.
	Extra bool
}

// Label returns the label that a field or a column derives from its column's
// name, as Filament derives it: "created_at" is "Created at", and
// "user__name" "User name".
func (f Field) Label() string {
	return localize.ColumnWords(f.Column)
}

// In returns the field in record, a pointer to a struct of the model's type,
// as a pointer: what [validation.FieldRules] and a decoder take.
func (f Field) In(record reflect.Value) any {
	return record.Elem().FieldByIndex(f.Index).Addr().Interface()
}

// Probe is a zero value of a model whose fields' addresses name its columns.
type Probe struct {
	value       reflect.Value
	model       reflect.Type
	fields      []db.Field
	formActions []FormAction
	entries     []Entry
	stepHooks   []StepHook
	// The form's extra input, if any.
	extra            *Probe
	stepHooksAllowed bool
	childrenAllowed  bool
	relatedAllowed   bool
	buttonsAllowed   bool
	uploadsAllowed   bool
	// The probe of the form around the items that p is of, its field that holds them, and the columns that the items
	// read of p.
	outer       *Probe
	list        string
	readByItems []string
}

// StepHook is a wizard step's AfterValidation: the step's label, the
// columns of its fields, and the hook over the form's state on operation's
// page, the values by column, which returns what it changed.
type StepHook struct {
	Step   string
	Fields []string
	Run    func(ctx context.Context, state FormState) (schema.FormStatePatch, error)
}

// AllowStepHooks lets the form that binds over the probe run its wizard
// steps' AfterValidation: the form of a resource, of a relation manager or of
// a schema page that submits, or an action's modal.
func (p *Probe) AllowStepHooks() {
	p.stepHooksAllowed = true
}

// AllowsStepHooks reports whether the form that binds over the probe may
// run its wizard steps' AfterValidation.
func (p *Probe) AllowsStepHooks() bool {
	return p.stepHooksAllowed
}

// AllowChildren lets a repeater that binds over the probe hold the model's
// related records, as a resource's create and edit form does, and the items
// of another such repeater.
func (p *Probe) AllowChildren() {
	p.childrenAllowed = true
}

// AllowsChildren reports whether a repeater that binds over the probe may
// hold the model's related records.
func (p *Probe) AllowsChildren() bool {
	return p.childrenAllowed
}

// AllowSaveButtons lets the form that binds over the probe have save
// buttons, as one that saves a record does.
func (p *Probe) AllowSaveButtons() {
	p.buttonsAllowed = true
}

// AllowsSaveButtons reports whether the form that binds over the probe may
// have save buttons.
func (p *Probe) AllowsSaveButtons() bool {
	return p.buttonsAllowed
}

// AllowUploads lets a custom field that binds over the probe, or over that of
// its lists' items, take files without a related value to keep them, as an
// action's modal does, whose run takes them.
func (p *Probe) AllowUploads() {
	p.uploadsAllowed = true
}

// AllowsUploads reports whether a custom field that binds over the probe may
// take files without a related value.
func (p *Probe) AllowsUploads() bool {
	return p.uploadsAllowed || p.outer != nil && p.outer.AllowsUploads()
}

// AllowRelated lets a layout that binds over the probe edit one of the
// model's related records, as a resource's create and edit form does.
func (p *Probe) AllowRelated() {
	p.relatedAllowed = true
}

// AllowsRelated reports whether a layout that binds over the probe may edit
// one of the model's related records.
func (p *Probe) AllowsRelated() bool {
	return p.relatedAllowed
}

// AddStepHook records hook, which the form that binds it takes with
// TakeStepHooks.
func (p *Probe) AddStepHook(hook StepHook) {
	p.stepHooks = append(p.stepHooks, hook)
}

// TakeStepHooks returns the step hooks bound since the last call, and
// forgets them.
func (p *Probe) TakeStepHooks() []StepHook {
	hooks := p.stepHooks
	p.stepHooks = nil

	return hooks
}

// NewProbe returns a probe of the model M and the pointer to it that a
// resource hands its form and table functions. Each relationship to one
// record holds a zero record, whose fields' addresses name its columns.
func NewProbe[M any]() (*Probe, *M) {
	model := new(M)

	return ProbeOfNew(model), model
}

// ProbeOf returns a probe whose fields are those of record, a pointer to a
// struct such as a filter's input, so that a pointer into it resolves to its
// column.
func ProbeOf(record any) *Probe {
	value := reflect.ValueOf(record)

	return &Probe{value: value, model: value.Type().Elem(), fields: db.Fields(value.Type().Elem())}
}

// ProbeOver returns a probe over the structs that record, a pointer to a
// struct, holds in its fields, such as a host's data beside the panel's own
// fields, so that a pointer into any of them resolves to its column. The
// first is the model that its errors name.
func ProbeOver(record any) *Probe {
	value := reflect.ValueOf(record)
	t := value.Type().Elem()
	probe := &Probe{value: value, model: t.Field(0).Type}
	for i := range t.NumField() {
		for _, field := range db.Fields(t.Field(i).Type) {
			probe.fields = append(probe.fields, db.Field{Column: field.Column, Index: append([]int{i}, field.Index...)})
		}
	}

	return probe
}

// WithExtra lets the probe resolve the fields of extra too, a form's extra
// input beside the model, as fields that no record holds.
func (p *Probe) WithExtra(extra *Probe) *Probe {
	p.extra = extra

	return p
}

// Value returns the probe, the pointer to the model whose fields' pointers
// name the fields that it resolves.
func (p *Probe) Value() any {
	return p.value.Interface()
}

// Model returns the name of the probe's model type, as a boot error names it.
func (p *Probe) Model() string {
	return p.model.Name()
}

// Type returns the probe's model type.
func (p *Probe) Type() reflect.Type {
	return p.model
}

// Column returns the probe's field that holds column, as a pointer to it
// resolves: a model's column, or an item's JSON name.
func (p *Probe) Column(column string) (Field, bool) {
	for _, field := range p.fields {
		if field.Column == column {
			return Field{Column: field.Column, Index: field.Index, Type: p.model.FieldByIndex(field.Index).Type}, true
		}
	}

	return Field{}, false
}

// Resolve returns the column that ptr, a pointer to a field of the probe,
// names. It fails on a pointer outside the probe, to a field that is no
// column (a db:"-" field, or a relation's model:"..." field), to an
// encrypted column, whose value never leaves the server, or to a column
// whose JSON name differs from the column's, since a form writes a field
// from the request's value under its column's name.
func (p *Probe) Resolve(ptr any) (Field, error) {
	return p.resolve(ptr, false)
}

// ResolveWriteOnly resolves ptr as Resolve does, and takes a column that the
// record's JSON leaves out with json:"-" too, such as a password's hash, for
// a field that never shows the stored value and writes the request's by its
// column.
func (p *Probe) ResolveWriteOnly(ptr any) (Field, error) {
	return p.resolve(ptr, true)
}

// ResolveRelated returns the field that ptr, a pointer to a field of the
// probe that no column holds, names by its JSON name: a field whose value a
// plugin's related value loads and writes in rows of its own.
func (p *Probe) ResolveRelated(ptr any) (Field, error) {
	target := reflect.ValueOf(ptr)
	if target.Kind() != reflect.Pointer || target.IsNil() {
		return Field{}, fmt.Errorf("%T isn't a pointer to a field of the %s that the function receives", ptr, p.Model())
	}
	if _, found, _ := p.find(target, true); found {
		return Field{}, fmt.Errorf("a related value's field of %s is a column: give it a field of its own that no column holds, tagged db:\"-\"", p.Model())
	}
	t := p.value.Elem().Type()
	for i := range t.NumField() {
		field := t.Field(i)
		value := p.value.Elem().Field(i)
		if !field.IsExported() || value.Type() != target.Type().Elem() || value.Addr().UnsafePointer() != target.UnsafePointer() {
			continue
		}
		name := jsonName(t, field.Index)
		if name == "" {
			return Field{}, fmt.Errorf("%s's %s field is left out of its JSON, where a related value's field shows its value: give it a json name", p.Model(), field.Name)
		}

		return Field{Column: name, Index: field.Index, Type: field.Type}, nil
	}

	return Field{}, fmt.Errorf("a field of type %s isn't a field of %s: pass a pointer to one of its fields, such as &p.Tags", target.Type().Elem(), p.Model())
}

func (p *Probe) resolve(ptr any, writeOnly bool) (Field, error) {
	target := reflect.ValueOf(ptr)
	if target.Kind() != reflect.Pointer || target.IsNil() {
		return Field{}, fmt.Errorf("%T isn't a pointer to a field of the %s that the function receives", ptr, p.Model())
	}
	field, found, err := p.find(target, writeOnly)
	if !found && p.extra != nil {
		field, found, err = p.extra.find(target, writeOnly)
		field.Extra = true
	}
	if err != nil {
		return Field{}, err
	}
	if !found {
		if relation, column, err := p.Related(ptr); relation != nil {
			if err != nil {
				return Field{}, err
			}
			named, err := p.Relation(relation)
			if err != nil {
				return Field{}, err
			}
			return Field{}, fmt.Errorf("it takes a column of %s itself, not the %s column of its %s relationship's record", p.Model(), column, named.Name)
		}
		return Field{}, fmt.Errorf("a field of type %s isn't a column of %s: pass a pointer to one of its columns' fields, such as &p.Name", target.Type().Elem(), p.Model())
	}

	return field, nil
}

func (p *Probe) find(target reflect.Value, writeOnly bool) (Field, bool, error) {
	for _, field := range p.fields {
		value, err := p.value.Elem().FieldByIndexErr(field.Index)
		if err != nil {
			// A nil embedded pointer holds no field of the probe.
			continue
		}
		if value.Type() != target.Type().Elem() || value.Addr().UnsafePointer() != target.UnsafePointer() {
			continue
		}
		if isEncrypted(value.Type()) {
			return Field{}, true, fmt.Errorf("%s's %s column is a crypt.Encrypted, which never leaves the server: show what it may tell with a computed column, such as table.NewComputedTextColumn, and write it from an action's input or a hook", p.Model(), field.Column)
		}
		if name := jsonName(p.value.Elem().Type(), field.Index); name != field.Column && (!writeOnly || name != "") {
			return Field{}, true, fmt.Errorf("%s's %s column is %q in JSON: tag it json:%q, the name its form and table use", p.Model(), field.Column, name, field.Column)
		}

		return Field{Column: field.Column, Index: field.Index, Type: value.Type()}, true, nil
	}

	return Field{}, false, nil
}

func isEncrypted(t reflect.Type) bool {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t.PkgPath() == "go.laravel.com/crypt" && strings.HasPrefix(t.Name(), "Encrypted[")
}

func jsonName(t reflect.Type, index []int) string {
	field := t.FieldByIndex(index)
	name, _, _ := strings.Cut(field.Tag.Get("json"), ",")
	switch name {
	case "":
		return field.Name
	case "-":
		return ""
	}

	return name
}
