package enums_test

import (
	"encoding/json/jsontext"
	"errors"
	"reflect"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/enums"
	"halogenhq.dev/halogen/schema"
)

// holders returns the structs that value's type reaches, with their fields of an enum.
func holders(t reflect.Type, found map[reflect.Type][]reflect.StructField) {
	switch t.Kind() {
	case reflect.Pointer, reflect.Slice, reflect.Array:
		holders(t.Elem(), found)
	case reflect.Map:
		holders(t.Key(), found)
		holders(t.Elem(), found)
	case reflect.Struct:
		if _, seen := found[t]; seen {
			return
		}
		found[t] = nil
		for i := range t.NumField() {
			field := t.Field(i)
			if !field.IsExported() {
				continue
			}
			if enums.Of(field.Type) != nil {
				found[t] = append(found[t], field)
			}
			holders(field.Type, found)
		}
	default:
	}
}

func TestEveryEnumFieldOfTheSchemaRefusesAValueThatTheContractDoesntList(t *testing.T) {
	found := map[reflect.Type][]reflect.StructField{}
	for _, root := range []any{schema.Panel{}, schema.Resource{}, schema.BuiltinComponent{}, schema.BuiltinColumn{}, schema.BuiltinFilter{}, schema.Widget{}, schema.RenderHookComponent{}} {
		holders(reflect.TypeOf(root), found)
	}
	checked := map[string]bool{}
	for holder, fields := range found {
		for _, field := range fields {
			value := reflect.New(holder)
			value.Elem().FieldByIndex(field.Index).SetString("no-such-value")
			unknown, ok := errors.AsType[enums.Unknown](errors.Join(enums.In(value.Interface())...))
			if !ok || unknown.Type != field.Type {
				t.Errorf("%s.%s takes a value that isn't a schema.%s", holder.Name(), field.Name, field.Type.Name())
			}
			value.Elem().FieldByIndex(field.Index).SetString(enums.Of(field.Type)[0])
			if problems := enums.In(value.Interface()); len(problems) != 0 {
				t.Errorf("%s.%s refuses its own: %v", holder.Name(), field.Name, problems)
			}
			checked[field.Type.Name()] = true
		}
	}
	t.Logf("%d enums", len(checked))
	for _, name := range []string{"Color", "Icon"} {
		if checked[name] {
			t.Errorf("%s, which a panel extends, is checked as an enum", name)
		}
	}
	if len(checked) < 40 {
		t.Errorf("only %d enums are checked", len(checked))
	}
}

func TestAnOpenComponentNamesItselfAndTheNearestValue(t *testing.T) {
	name := map[string]jsontext.Value{"name": jsontext.Value(`"title"`), "hiddenOn": jsontext.Value(`["edti","view","edti"]`)}
	custom := map[string]jsontext.Value{"custom": jsontext.Value(`"field"`), "name": jsontext.Value(`"map"`), "hiddenOn": jsontext.Value(`["somewhere"]`)}
	form := schema.Form{Components: []schema.Component{{Component: "TextInput", Props: name}, {Component: "place-picker", Props: custom}}}

	var got []string
	for _, problem := range enums.In(form) {
		got = append(got, problem.Error())
	}

	want := []string{
		`the title TextInput: "edti" isn't a schema.Operation: did you mean "edit"?`,
		`the map place-picker: "somewhere" isn't a schema.Operation, which is one of create, edit, view`,
	}
	if !slices.Equal(got, want) {
		t.Errorf("the problems are %q, not %q", got, want)
	}
}

func TestAKeyOfAMapIsAValueToo(t *testing.T) {
	span := schema.NewResponsive(1).From("mdd", 2)

	if problems := enums.In(span); len(problems) != 1 || problems[0].Error() != `"mdd" isn't a schema.ContainerSize: did you mean "md"?` {
		t.Errorf("the problems are %v", problems)
	}
}
