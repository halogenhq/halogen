package validate

import (
	"context"
	"encoding"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"strconv"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Query validates texts, the values that a query string gives the fields of
// inputs by column, a text or a list of texts each, as a create's form
// validates its body, and returns them as an I, whose probe the fields point
// into, with the values as JSON by column. Each text reads as its field's
// type, and one that doesn't fails as the framework's binding fails it, such
// as a date that isn't one; an empty text is left out, and a field left out
// takes its default. Fields that fail come back in failed, with the
// request's own values.
func Query[I any](ctx context.Context, inputs []bind.Input, texts map[string]any) (*I, map[string]jsontext.Value, validation.Errors, error) {
	submitted := map[string]any{}
	sent := map[string]any{}
	invalid := map[jsontext.Pointer]validation.Failure{}
	for _, input := range inputs {
		text, ok := texts[input.Field.Column]
		if !ok {
			continue
		}
		value, rule, ok := typed(text, input.WireType())
		switch {
		case rule != "":
			invalid[jsontext.Pointer("/"+input.Field.Column)] = validation.Failure{Rule: rule}
			sent[input.Field.Column] = text
		case ok:
			submitted[input.Field.Column] = value
			sent[input.Field.Column] = value
		}
	}
	defaults, _, err := startValues(ctx, inputs, submitted, true)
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
		rules = append(rules, Field{Ptr: wire.Elem().Field(i).Addr().Interface(), Rules: WithMessages(own, field.MessagesIn(ctx)), Label: field.AttributeIn(ctx)})
	}
	failed, err := validation.Validator{}.Validate(ctx, validation.Input{Target: wire.Interface(), Data: sent, Invalid: invalid, Fields: rules})
	if err != nil || len(failed) > 0 {
		return nil, jsonValues(sent), failed, err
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
// t, and false when it holds none. A text that doesn't read as a t returns
// the rule that it fails, by the framework's binding's names.
func typed(text any, t reflect.Type) (any, string, bool) {
	for t != nil && t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if list, ok := text.([]string); ok {
		if t == nil || (t.Kind() != reflect.Slice && t.Kind() != reflect.Array) {
			return nil, "list", false
		}
		items := make([]any, 0, len(list))
		for _, item := range list {
			value, rule, ok := typed(item, t.Elem())
			if rule != "" {
				return nil, rule, false
			}
			if ok {
				items = append(items, value)
			}
		}
		return items, "", true
	}
	value, _ := text.(string)
	if value == "" {
		return nil, "", false
	}
	if t == nil {
		return value, "", true
	}
	if t.Implements(textUnmarshaler) || reflect.PointerTo(t).Implements(textUnmarshaler) {
		if reflect.New(t).Interface().(encoding.TextUnmarshaler).UnmarshalText([]byte(value)) != nil {
			if t == reflect.TypeFor[date.Date]() || t == reflect.TypeFor[time.Time]() {
				return nil, "date", false
			}
			return nil, "invalid", false
		}
		return value, "", true
	}
	var parsed any
	var err error
	rule := ""
	switch t.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		parsed, err = strconv.ParseInt(value, 10, 64)
		rule = "integer"
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		parsed, err = strconv.ParseUint(value, 10, 64)
		rule = "integer"
	case reflect.Float32, reflect.Float64:
		parsed, err = strconv.ParseFloat(value, 64)
		rule = "numeric"
	case reflect.Bool:
		parsed, err = strconv.ParseBool(value)
		rule = "boolean"
	case reflect.Slice, reflect.Array:
		return typed([]string{value}, t)
	default:
		parsed = value
	}
	if err != nil {
		return nil, rule, false
	}

	return parsed, "", true
}

var textUnmarshaler = reflect.TypeFor[encoding.TextUnmarshaler]()
