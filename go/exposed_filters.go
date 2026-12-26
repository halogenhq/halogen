package halogen

import (
	"reflect"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/enums"
	"halogenhq.dev/halogen/schema"
)

// The choice of a select filter's that keeps the records without a value.
const emptyFilterChoice = "__empty"

// filterSchemas are the JSON Schemas of the values that the list's filters take, by the filters' names, as the user sees
// them in shown, whose fields access answers. A query builder's has none: its value is a tree that only its own editor writes well.
func (e exposed) filterSchemas(list *bind.Table, shown []schema.Filter, access func([]bind.Input) (bind.Access, error)) (map[string]any, error) {
	properties := map[string]any{}
	for _, filter := range shown {
		index := slices.IndexFunc(list.Filters, func(bound bind.Filter) bool { return bound.Name == filter.Name })
		if index < 0 {
			continue
		}
		described, err := e.filterSchema(list.Filters[index], filter, access)
		if err != nil {
			return nil, err
		}
		if described != nil {
			described["title"] = filter.Label
			properties[filter.Name] = described
		}
	}

	return map[string]any{"type": "object", "properties": properties, "additionalProperties": false}, nil
}

func (e exposed) filterSchema(bound bind.Filter, shown schema.Filter, access func([]bind.Input) (bind.Access, error)) (map[string]any, error) {
	if bound.Input != nil {
		// A field that the value leaves out is the zero one of its type.
		described := typeSchema(bound.Input)
		delete(described, "required")
		return described, nil
	}
	either := func(on, off string) map[string]any {
		return map[string]any{"oneOf": []any{titled(true, on), titled(false, off)}}
	}
	switch shown.Component {
	case "SelectFilter":
		var choice schema.SelectFilter
		err := remarshal(shown, &choice)
		return e.selectFilterSchema(bound, choice), err
	case "TernaryFilter":
		var ternary schema.TernaryFilter
		err := remarshal(shown, &ternary)
		return either(textOr(ternary.TrueLabel), textOr(ternary.FalseLabel)), err
	case "TrashedFilter":
		return either("With deleted records", "Only deleted records"), nil
	case "DateFilter":
		var dates schema.DateFilter
		err := remarshal(shown, &dates)
		end := "[0-9]{4}-[0-9]{2}-[0-9]{2}"
		if dates.Time != nil && *dates.Time {
			end += "(?:T[0-9]{2}:[0-9]{2})?"
		}
		return map[string]any{
			"anyOf": []any{
				map[string]any{"type": "string", "enum": enums.Of(reflect.TypeFor[schema.DateRange]())},
				map[string]any{"type": "string", "pattern": `^(?:(?:` + end + `)?\.\.(?:` + end + `)?)$`},
			},
			"description": "A range that moves with today, or the range `from..until`, inclusive, either end of which may be left out.",
		}, err
	case "QueryFilter":
		var query schema.QueryFilter
		if err := remarshal(shown, &query); err != nil || query.Form == nil {
			return map[string]any{"const": true}, err
		}
		seen, err := access(bound.Inputs)
		write, _ := writeSchemaOf(bound.Inputs, fieldProps(query.Form.Components), seen, nil, schema.OperationCreate)
		return write.document(), err
	}

	return nil, nil
}

// One of the filter's options, or without any a value of the column, a related record's key, or the text that a
// filter of a query takes.
func (e exposed) selectFilterSchema(bound bind.Filter, shown schema.SelectFilter) map[string]any {
	value := map[string]any{"type": []any{"string", "integer"}}
	if bound.Column == "" && bound.Related == nil {
		value = map[string]any{"type": "string"}
	} else if field, ok := bind.ColumnField(e.resource.modelType(), bound.Column); ok && bound.Related == nil {
		t := field.Type
		for t.Kind() == reflect.Pointer {
			t = t.Elem()
		}
		value = typeSchema(t)
	}
	choices := choicesOf(shown.Options, kindOf(value))
	hasOptions := len(choices) > 0
	if shown.EmptyOption != nil && *shown.EmptyOption {
		label := "None"
		if shown.EmptyOptionLabel != nil {
			label = *shown.EmptyOptionLabel
		}
		choices = append(choices, titled(emptyFilterChoice, label))
	}
	switch {
	case hasOptions:
		value = map[string]any{"oneOf": choices}
	case len(choices) > 0:
		value = map[string]any{"anyOf": append([]any{value}, choices...)}
	}
	if shown.Multiple != nil && *shown.Multiple {
		return map[string]any{"type": "array", "items": value}
	}

	return value
}

func titled(value any, label string) map[string]any {
	choice := map[string]any{"const": value}
	if label != "" {
		choice["title"] = label
	}

	return choice
}

func textOr(text *string) string {
	if text == nil {
		return ""
	}

	return *text
}
