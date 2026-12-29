package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// withoutPages is what a resource that declares no form and no table reads and writes its records as.
type withoutPages struct {
	represent      func(record any) any
	representation reflect.Type
	// The input, which validates itself and fills the record, or nil for a resource that writes nothing.
	input *wholeInput
}

// wholeInput is the whole of what a write of a resource without pages takes.
type wholeInput struct {
	typ  reflect.Type
	fill func(input, record any)
}

// Representation answers for each record of a resource that declares no form
// and no table, and so has no pages, with what represent builds from it: in
// the HTTP API, the MCP server and the assistant alike, unless api.Access's
// own Representation replaces it for the API:
//
//	resource.Representation(func(delivery *models.Delivery) DeliveryStats { ... })
//
// The type's JSON Schema describes the records in the API's document, and a
// write's event carries the changes of its fields. The resource fails to
// boot with a form or a table beside it.
func (r *Resource[M, U]) Representation[T any](represent func(record *M) T) *Resource[M, U] {
	r.engine.withoutPages.represent = func(record any) any { return represent(record.(*M)) }
	r.engine.withoutPages.representation = reflect.TypeFor[T]()

	return r
}

// Input takes I for a create and an update of a resource without pages,
// which fill copies into the record:
//
//	resource.Input(func(report ReportedDelivery, delivery *models.Delivery) {
//		delivery.IssueID, delivery.Delivered = report.IssueID, report.Delivered
//	})
//
// A write asks the policy first. It then decodes the body into I, refusing a
// member that I doesn't declare, and validates it with the rules of its Rules
// method and the resource's RulesFunc of the column of each of its members,
// before the hooks, the event and the log run as for any write. No form field
// checks the key of a related record, so give its column an exists rule in
// RulesFunc, within the panel's tenant. An update takes the whole of I. Without Input, the resource fails to boot when an access opens
// a create or an update.
func (r *Resource[M, U]) Input[I any](fill func(input I, record *M)) *Resource[M, U] {
	r.engine.withoutPages.input = &wholeInput{
		typ:  reflect.TypeFor[I](),
		fill: func(input, record any) { fill(*input.(*I), record.(*M)) },
	}

	return r
}

// hasPages reports whether the resource has pages, which it declares with its table.
func (r *resource) hasPages() bool {
	return r.withoutPages.represent == nil
}

// pagelessProblems are a resource's that declares a form without a table, or neither without a representation, or a
// table beside a representation.
func (r *resource) pagelessProblems() []error {
	declared := r.withoutPages
	switch {
	case r.managed || r.lens != nil:
		return nil
	case r.form != nil && r.table == nil:
		return []error{errors.New("it has a form and no table: give it one with Table, or neither for a resource without pages")}
	case r.form == nil && r.table == nil && declared.represent == nil:
		return []error{errors.New("it has no form and no table, so no pages: give it a Representation, which its records read as, or a table")}
	case r.table != nil && declared.represent != nil:
		return []error{errors.New("its Representation is the shape of a resource without pages: this one's records read as its pages show them, which api.Access's Representation replaces for the HTTP API")}
	case r.table != nil && declared.input != nil:
		return []error{errors.New("its Input is the whole input of a resource without pages: this one's form takes its writes, which api.Access's Input replaces for the HTTP API")}
	case declared.input != nil && declared.input.typ.Kind() != reflect.Struct:
		return []error{fmt.Errorf("its Input takes a %s: take a struct, whose members fill the record", declared.input.typ)}
	}
	if r.hasPages() {
		return nil
	}
	var problems []error
	refuse := func(declared bool, what string) {
		if declared {
			problems = append(problems, fmt.Errorf("it has no pages, so nothing for its %s to build or word: remove it", what))
		}
	}
	refuse(r.infolist != nil, "Infolist")
	refuse(len(r.lenses) > 0, "Lenses")
	refuse(len(r.managers) > 0, "RelationManagers")
	refuse(r.subNavigation != nil, "RecordSubNavigation")
	refuse(r.simple, "Simple")
	refuse(r.discussions, "Discussions")
	refuse(r.exporter != nil, "Export")
	refuse(r.importer != nil, "Import")
	refuse(r.badge != nil, "NavigationBadgeFunc")
	refuse(r.formLocked != nil, "FormLockedFunc")
	refuse(r.newExtra != nil, "FormWithExtra")
	refuse(r.search.columns != nil, "GloballySearchableAttributes")
	refuse(r.in != nil, "Cluster")
	refuse(r.nested != nil, "nesting")

	return problems
}

// pagelessExposure reads the records of a resource without pages as its representation, and takes its input, unless the
// access replaces either.
func (r *resource) pagelessExposure(at bind.Interface, exposure *bind.Exposure) []error {
	if r.hasPages() {
		return nil
	}
	if exposure.Represent == nil {
		exposure.Represent, exposure.Representation = r.withoutPages.represent, r.withoutPages.representation
	}
	if exposure.Input != nil {
		return []error{fmt.Errorf("its %s access's Input fills a form, which a resource without pages has none of: its own Input takes the write", at)}
	}
	input := r.withoutPages.input
	if input == nil {
		if exposure.Creates || exposure.Updates {
			return []error{fmt.Errorf("its %s access opens creating or updating a record, which a resource without pages writes from its Input alone: give it one, or open neither", at)}
		}
		return nil
	}
	if exposure.InputType == nil {
		exposure.InputType = input.typ
	}

	return nil
}

// inputWriteSchema is what a write of a resource without pages takes: the members of its input, each of which it
// requires.
func (r *resource) inputWriteSchema() writeSchema {
	write := writeSchema{properties: map[string]any{}}
	if r.withoutPages.input == nil {
		return write
	}
	described := typeSchema(r.withoutPages.input.typ)
	if properties, ok := described["properties"].(map[string]any); ok {
		write.properties = properties
	}
	if required, ok := described["required"].([]any); ok {
		for _, name := range required {
			if name, ok := name.(string); ok {
				write.required = append(write.required, name)
			}
		}
	}

	return write
}

// checkInput decodes a write of a resource without pages into its input and validates it, by the input's own rules and
// the resource's RulesFunc of the column of each member, on record, nil on a create. A Precognition request stops once
// the input is valid.
func (r *resource) checkInput(ctx context.Context, record any, w write) (written, error) {
	declared := r.withoutPages.input
	if declared == nil {
		return written{}, web.Errorf(404, "Not Found")
	}
	body, err := json.Marshal(w.values)
	if err != nil {
		return written{}, err
	}
	input := reflect.New(declared.typ)
	if err := json.Unmarshal(body, input.Interface(), json.RejectUnknownMembers(true)); err != nil {
		return written{}, refusedBody(err)
	}
	// The rules read what the body sent, so that a zero it holds is no missing value.
	var sent map[string]any
	if err := json.Unmarshal(body, &sent); err != nil {
		return written{}, err
	}
	failed, err := validation.Validator{}.Validate(ctx, validation.Input{Target: input.Interface(), Data: sent})
	if err != nil {
		return written{}, err
	}
	var own []validation.FieldRules
	for _, member := range inputMembers(declared.typ) {
		for _, rules := range r.resolved.columnRules[member.name] {
			more, err := rules(ctx, record)
			if err != nil {
				return written{}, err
			}
			own = append(own, validate.Field{Ptr: input.Elem().FieldByIndex(member.index).Addr().Interface(), Rules: more})
		}
	}
	if len(own) > 0 {
		more, err := validation.Validator{}.Validate(ctx, validation.Input{Target: input.Interface(), Data: sent, Fields: own})
		if err != nil {
			return written{}, err
		}
		failed = append(failed, more...)
	}
	if len(failed) > 0 {
		return written{}, &web.InputError{Fields: failed}
	}
	if w.check != nil {
		return written{}, stepValidation(ctx, nil, nil, schema.OperationCreate, *w.check, nil)
	}

	return written{scratch: reflect.ValueOf(r.model.New()), input: input.Interface()}, nil
}

// emptyTable is the list of a resource without pages, which has no columns.
func emptyTable(probe *bind.Probe, title string) (bind.Table, error) {
	return table.New().BindTable(probe, title)
}

// inputValues are the columns whose values input changes on record, as a save writes them.
func (r *resource) inputValues(record, input any) db.Values {
	filled := r.model.Copy(record)
	r.withoutPages.input.fill(input, filled)
	values := db.Values{}
	from, to := reflect.ValueOf(record).Elem(), reflect.ValueOf(filled).Elem()
	for _, field := range db.Fields(r.model.Type()) {
		value := to.FieldByIndex(field.Index).Interface()
		if !reflect.DeepEqual(from.FieldByIndex(field.Index).Interface(), value) {
			values[field.Column] = value
		}
	}

	return values
}

// inputTakes reports whether the input of a resource without pages has a member of column.
func (r *resource) inputTakes(column string) bool {
	if r.withoutPages.input == nil {
		return false
	}

	return slices.ContainsFunc(inputMembers(r.withoutPages.input.typ), func(member wholeInputMember) bool { return member.name == column })
}

type wholeInputMember struct {
	name  string
	index []int
}

// inputMembers are the members of an input struct by the names that JSON reads them under.
func inputMembers(t reflect.Type) []wholeInputMember {
	var members []wholeInputMember
	for _, field := range reflect.VisibleFields(t) {
		if !field.IsExported() || field.Anonymous {
			continue
		}
		name, _, _ := strings.Cut(field.Tag.Get("json"), ",")
		switch name {
		case "-":
			continue
		case "":
			name = field.Name
		}
		members = append(members, wholeInputMember{name: name, index: field.Index})
	}

	return members
}

// representedChanges are what a write changed in the fields of a record's representation, which hold nothing that a
// client may not read.
func (r *resource) representedChanges(before, after any) ([]FieldChange, error) {
	fields := func(record any) (map[string]jsontext.Value, error) {
		values := map[string]jsontext.Value{}
		if record == nil {
			return values, nil
		}
		return values, remarshal(r.withoutPages.represent(record), &values)
	}
	old, err := fields(before)
	if err != nil {
		return nil, err
	}
	current, err := fields(after)
	if err != nil {
		return nil, err
	}
	var changes []FieldChange
	for _, name := range slices.Sorted(func(yield func(string) bool) {
		for name := range current {
			if !yield(name) {
				return
			}
		}
		for name := range old {
			if _, ok := current[name]; !ok && !yield(name) {
				return
			}
		}
	}) {
		change := FieldChange{Field: name, Old: jsontext.Value("null"), New: jsontext.Value("null")}
		if value, ok := old[name]; ok {
			change.Old = value
		}
		if value, ok := current[name]; ok {
			change.New = value
		}
		if before != nil && bind.SameJSON(change.Old, change.New) {
			continue
		}
		changes = append(changes, change)
	}

	return changes, nil
}
