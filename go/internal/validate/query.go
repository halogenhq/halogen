package validate

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"strconv"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Query validates texts, the values that a query string gives the fields of
// inputs by column, a text or a list of texts each, as a create's form
// validates its body, and returns them as an I, whose probe the fields point
// into, with the values as JSON by column. Each text reads as its field's
// type, and one that doesn't is left out, as an empty text is; a field left
// out takes its default. Fields that fail their rules come back in failed,
// with the request's own values.
func Query[I any](ctx context.Context, inputs []bind.Input, texts map[string]any) (*I, map[string]jsontext.Value, validation.Errors, error) {
	submitted := map[string]any{}
	for _, input := range inputs {
		text, ok := texts[input.Field.Column]
		if !ok {
			continue
		}
		if value, ok := typed(text, input.WireType()); ok {
			submitted[input.Field.Column] = value
		}
	}
	defaults, _, err := startValues(ctx, inputs, submitted)
	if err != nil {
		return nil, nil, nil, err
	}
	wire := Wire(inputs, schema.OperationCreate)
	encoded, err := json.Marshal(submitted)
	if err != nil {
		return nil, nil, nil, err
	}
	if err := json.Unmarshal(encoded, wire.Interface(), json.RejectUnknownMembers(false)); err != nil {
		return nil, nil, nil, err
	}
	rules := make([]validation.FieldRules, 0, len(inputs))
	for i, field := range inputs {
		if _, ok := defaults[i]; ok {
			continue
		}
		own := field.RulesOn(schema.OperationCreate, false)
		if field.Exists != nil {
			own = append(own[:len(own):len(own)], field.Exists)
		}
		rules = append(rules, Field{Ptr: wire.Elem().Field(i).Addr().Interface(), Rules: WithMessages(own, field.Messages), Label: field.AttributeIn(ctx)})
	}
	failed, err := validation.Validator{}.Validate(ctx, validation.Input{Target: wire.Interface(), Data: submitted, Fields: rules})
	if err != nil || len(failed) > 0 {
		return nil, jsonValues(submitted), failed, err
	}
	values := map[string]any{}
	input := new(I)
	target := reflect.ValueOf(input).Elem()
	for i, field := range inputs {
		value := wire.Elem().Field(i)
		if start, ok := defaults[i]; ok {
			if err := json.Unmarshal(start, value.Addr().Interface()); err != nil {
				return nil, nil, nil, fmt.Errorf("halogen: the default of the %s filter: %w", field.Field.Column, err)
			}
		} else if _, sent := submitted[field.Field.Column]; !sent {
			continue
		}
		values[field.Field.Column] = value.Interface()
		column := target.FieldByIndex(field.Field.Index)
		if field.Dehydrate == nil {
			column.Set(value)
			continue
		}
		if err := field.Dehydrate(value, column); err != nil {
			return nil, nil, nil, fmt.Errorf("halogen: the %s filter: %w", field.Field.Column, err)
		}
	}

	return input, jsonValues(values), nil, nil
}

// jsonValues returns values as JSON, by column.
func jsonValues(values map[string]any) map[string]jsontext.Value {
	encoded := make(map[string]jsontext.Value, len(values))
	for column, value := range values {
		if data, err := json.Marshal(value); err == nil {
			encoded[column] = data
		}
	}

	return encoded
}

// typed returns text, a query string's text or list of texts, as a value of
// t, and false when it holds none or doesn't read as one.
func typed(text any, t reflect.Type) (any, bool) {
	for t != nil && t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if list, ok := text.([]string); ok {
		if t == nil || (t.Kind() != reflect.Slice && t.Kind() != reflect.Array) {
			return nil, false
		}
		items := make([]any, 0, len(list))
		for _, item := range list {
			value, ok := typed(item, t.Elem())
			if !ok {
				return nil, false
			}
			items = append(items, value)
		}
		return items, true
	}
	value, _ := text.(string)
	if value == "" {
		return nil, false
	}
	if t == nil {
		return value, true
	}
	var parsed any
	var err error
	switch t.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		parsed, err = strconv.ParseInt(value, 10, 64)
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		parsed, err = strconv.ParseUint(value, 10, 64)
	case reflect.Float32, reflect.Float64:
		parsed, err = strconv.ParseFloat(value, 64)
	case reflect.Bool:
		parsed, err = strconv.ParseBool(value)
	case reflect.Slice, reflect.Array:
		return typed([]string{value}, t)
	default:
		parsed = value
	}

	return parsed, err == nil
}
