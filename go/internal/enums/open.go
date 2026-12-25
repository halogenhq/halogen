package enums

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"

	"halogenhq.dev/halogen/schema"
)

// A row of a form's actions has no type in package schema.
type actions struct {
	schema.Visibility

	Actions []schema.FormAction `json:"actions"`
}

// typed returns what an open component, column or filter is, with its name.
func typed(v reflect.Value) (reflect.Value, string, bool) {
	var into any
	var name string
	switch open := v.Interface().(type) {
	case schema.Component:
		name = named(open.Props, open.Component)
		switch custom, isCustom := text(open.Props, "custom"); {
		case custom == "field":
			into = new(schema.CustomField)
		case custom == "layout":
			into = new(schema.CustomLayout)
		case isCustom:
			into = new(schema.CustomEntry)
		case open.Component == "Actions":
			into = new(actions)
		default:
			into = new(schema.BuiltinComponent)
		}
	case schema.Column:
		name, into = named(open.Props, open.Component), new(schema.BuiltinColumn)
		if _, ok := open.Props["custom"]; ok {
			into = new(schema.CustomColumn)
		}
	case schema.Filter:
		name, into = "the "+open.Name+" "+open.Component, new(schema.BuiltinFilter)
		if _, ok := open.Props["custom"]; ok {
			into = new(schema.CustomFilter)
		}
	default:
		return v, "", false
	}
	encoded, err := json.Marshal(v.Interface())
	if err == nil {
		err = json.Unmarshal(encoded, into)
	}
	if err != nil {
		return reflect.Value{}, name, true
	}

	return reflect.ValueOf(into), name, true
}

func named(props map[string]jsontext.Value, component string) string {
	if name, ok := text(props, "name"); ok {
		return "the " + name + " " + component
	}

	return "a " + component
}

func text(props map[string]jsontext.Value, key string) (string, bool) {
	encoded, ok := props[key]
	if !ok {
		return "", false
	}
	var value string
	err := json.Unmarshal(encoded, &value)

	return value, err == nil
}
