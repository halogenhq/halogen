package halogen

import (
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The zero value of any other column is inserted as it is, rather than refused.
func requiredColumns(model reflect.Type, key string) []string {
	var required []string
	for _, field := range db.Fields(model) {
		structField := model.FieldByIndex(field.Index)
		_, options, _ := strings.Cut(structField.Tag.Get("db"), ",")
		switch {
		case structField.Type.Kind() == reflect.Pointer,
			field.Column == key, field.Column == "created_at", field.Column == "updated_at",
			slices.Contains(strings.Split(options, ","), "default"):
			continue
		}
		required = append(required, field.Column)
	}

	return required
}

func leftOut(inputs []bind.Input, required []string) []string {
	given := map[string]bool{}
	for _, input := range inputs {
		if input.Default != nil || input.DefaultFunc != nil || input.FillOnCreate != nil {
			given[input.Field.Column] = true
		}
	}
	var fields []string
	for _, input := range inputs {
		column := input.Field.Column
		// The layout of a belongs-to's record gives the foreign key.
		gives := input.Children != nil && input.Children.Precedes()
		if gives {
			column = input.Children.Local.Column
		}
		if !slices.Contains(required, column) || given[column] || slices.Contains(fields, column) {
			continue
		}
		conditions := input.Conditions
		canBeLeftOut := !input.Writes(schema.OperationCreate) || conditions.VisibleWhen != nil || conditions.HiddenWhen != nil ||
			conditions.DisabledWhen != nil || input.VisibleFor != nil || input.EditableFor != nil
		if canBeLeftOut || !gives && !slices.Contains(input.RequiredOn, schema.OperationCreate) {
			fields = append(fields, column)
		}
	}

	return fields
}

// The panel checks it as it registers the resource, so that Boot alone still draws a form of a field or two.
func (r *resource) requiredColumnsProblem() error {
	if r.pages.withoutCreate || r.isStored() {
		return nil
	}
	problems := childColumnProblems(r.resolved.inputs)
	// A replaced create sets what the form leaves out.
	if fields := leftOut(r.resolved.inputs, requiredColumns(r.model.Type(), r.resolved.keyColumn)); len(fields) > 0 && r.lifecycle.createRecord == nil {
		problems = append(problems, fmt.Errorf("its form: a create could leave out %s, whose column the model requires: show the field on create, with no expression or policy that hides or locks it, and make it Required or RequiredOn(schema.OperationCreate), give it a Default, set it with a Hidden field's FillOnCreateFunc, or make the column a pointer or tag it db:\",default\"",
			strings.Join(fields, ", ")))
	}

	return errors.Join(problems...)
}

// An item creates its related record on the edit page too, with the foreign key and the position that the save sets.
func childColumnProblems(inputs []bind.Input) []error {
	var problems []error
	for _, input := range inputs {
		children := input.Children
		if children == nil {
			continue
		}
		required := slices.DeleteFunc(requiredColumns(children.Relation.Related, children.Key.Column), func(column string) bool {
			return column == children.Foreign.Column || children.Position != nil && column == children.Position.Column
		})
		if fields := leftOut(children.Inputs, required); len(fields) > 0 {
			what := "repeater: an item"
			if children.One() {
				what = "relationship: its record"
			}
			problems = append(problems, fmt.Errorf("its form's %s %s could leave out %s, whose column %s requires: show the field, with no expression or policy that hides or locks it, and make it Required, or make the column a pointer or tag it db:\",default\"",
				children.Relation.Name, what, strings.Join(fields, ", "), children.Relation.Related.Name()))
		}
		problems = append(problems, childColumnProblems(children.Inputs)...)
	}

	return problems
}
