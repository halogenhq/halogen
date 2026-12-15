package halogen

import (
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
		if !slices.Contains(required, column) || given[column] || slices.Contains(fields, column) {
			continue
		}
		conditions := input.Conditions
		canBeLeftOut := !input.Writes(schema.OperationCreate) || conditions.VisibleWhen != nil || conditions.HiddenWhen != nil ||
			conditions.DisabledWhen != nil || input.VisibleFor != nil || input.EditableFor != nil
		if canBeLeftOut || !slices.Contains(input.RequiredOn, schema.OperationCreate) {
			fields = append(fields, column)
		}
	}

	return fields
}

// The panel checks it as it registers the resource, so that Boot alone still draws a form of a field or two.
func (r *Resource[M, U]) requiredColumnsProblem() error {
	if r.withoutCreate || r.records != nil {
		return nil
	}
	fields := leftOut(r.inputs, requiredColumns(reflect.TypeFor[M](), r.keyColumn))
	if len(fields) == 0 {
		return nil
	}

	return fmt.Errorf("its form: a create could leave out %s, whose column the model requires: show the field on create, with no expression or policy that hides or locks it, and make it Required or RequiredOn(schema.OperationCreate), give it a Default, set it with a Hidden field's FillOnCreateFunc, or make the column a pointer or tag it db:\",default\"",
		strings.Join(fields, ", "))
}
