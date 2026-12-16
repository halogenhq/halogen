package validate

import (
	"bytes"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ItemsForProcessing fails with a 413 when submitted, a request's input by
// column, holds more items in one of the lists of inputs than the list
// processes, before anything reads them.
func ItemsForProcessing(inputs []bind.Input, submitted map[string]any) error {
	for _, input := range inputs {
		if input.Items == nil || input.Items.MaxItemsForProcessing == 0 {
			continue
		}
		list, ok := submitted[input.Field.Column].([]any)
		if ok && len(list) > input.Items.MaxItemsForProcessing {
			return web.Errorf(http.StatusRequestEntityTooLarge, "The `%s` field processes at most %d items.", input.Field.Column, input.Items.MaxItemsForProcessing)
		}
	}

	return nil
}

// Items validates the items of the lists among inputs that wire, the
// request's input bound to Wire(inputs, operation), holds, of the inputs at
// validated alone. Each item passes the rules of its form's fields over its
// own values, which also decide its expressions, and takes the place of its
// values in the list as a [bind.Item], which the list's Dehydrate writes. A
// list's errors join failed, the failure of the input's own rules, in which
// a member of a field's value fails under the field, as a struct's own Rules
// do: an item's under its path, such as speakers.1.name, or a block's under
// its data, as sections.2.data.title; an item that isn't an object, or a
// block of no type the list declares, under its path; and a list over a type
// of block's most under the list. A distinct field's value that an earlier
// item holds fails on the later item.
func Items(r *web.Request, inputs []bind.Input, validated []int, wire reflect.Value, operation schema.Operation, failed error) error {
	var invalid validation.Errors
	bag := ""
	if failed != nil {
		input, ok := errors.AsType[*web.InputError](failed)
		if !ok {
			return failed
		}
		invalid, bag = onFields(inputs, input.Fields), input.Bag
	}
	for _, i := range validated {
		field := inputs[i]
		if field.Items == nil {
			continue
		}
		// A list that failed to bind binds as none.
		list, _ := wire.Elem().Field(i).Interface().([]any)
		listed, err := validateList(r, field, list, operation)
		if err != nil {
			return err
		}
		for _, failure := range listed {
			for _, message := range failure.Messages {
				invalid.Add(failure.Field, message)
			}
		}
	}
	if len(invalid) == 0 {
		return nil
	}

	return &web.InputError{Fields: invalid, Bag: bag}
}

// The page shows a field's errors under its path, and a list's items' under
// theirs, so the failures of a member of a value that isn't a list, such as
// a point's location.lng, are the field's.
func onFields(inputs []bind.Input, failed validation.Errors) validation.Errors {
	var invalid validation.Errors
	for _, failure := range failed {
		column, under, nested := strings.Cut(failure.Field, ".")
		member, _, _ := strings.Cut(under, ".")
		if _, err := strconv.Atoi(member); nested && err != nil && slices.ContainsFunc(inputs, func(input bind.Input) bool {
			return input.Field.Column == column && input.Items == nil
		}) {
			failure.Field = column
		}
		for _, message := range failure.Messages {
			invalid.Add(failure.Field, message)
		}
	}

	return invalid
}

func validateList(r *web.Request, field bind.Input, list []any, operation schema.Operation) (validation.Errors, error) {
	column, items := field.Field.Column, field.Items
	attribute := field.AttributeIn(r)
	var invalid validation.Errors
	counts := map[string]int{}
	for index, value := range list {
		path := column + "." + strconv.Itoa(index)
		values, ok := value.(map[string]any)
		kind, known := (*bind.ItemKind)(nil), ok
		if ok {
			block := ""
			if items.Blocks {
				block, _ = values["type"].(string)
				switch data := values["data"].(type) {
				case nil:
					values = map[string]any{}
				case map[string]any:
					values = data
				default:
					known = false
				}
			}
			if known {
				kind, known = items.Kind(block)
			}
		}
		if !known {
			invalid.Add(path, fmt.Sprintf("Item %d of the %s field is invalid.", index+1, attribute))
			continue
		}
		counts[kind.Block]++
		item, failed, err := validateItem(r, kind, values, operation)
		if err != nil {
			return nil, err
		}
		if items.Blocks {
			path += ".data"
		}
		for _, failure := range failed {
			for _, message := range failure.Messages {
				invalid.Add(path+"."+failure.Field, message)
			}
		}
		list[index] = item
	}
	for _, kind := range items.Kinds {
		if kind.MaxItems > 0 && counts[kind.Block] > kind.MaxItems {
			blocks := "blocks"
			if kind.MaxItems == 1 {
				blocks = "block"
			}
			invalid.Add(column, fmt.Sprintf("The %s field holds at most %d %s %s.", attribute, kind.MaxItems, kind.Label.Message(r), blocks))
		}
	}
	for _, failure := range distinct(r, column, items, list) {
		invalid.Add(failure.Field, failure.Messages[0])
	}

	return invalid, nil
}

// Laravel for Go gathers nested rules only from a type of its own, so each item validates as a request's body (LG2).
func validateItem(r *web.Request, kind *bind.ItemKind, values map[string]any, operation schema.Operation) (bind.Item, validation.Errors, error) {
	values = cleaned(r, kind.Inputs, values, operation)
	states, _, _ := bind.ResolveStates(kind.Inputs, values, operation, bind.Access{})
	body, err := json.Marshal(values)
	if err != nil {
		return bind.Item{}, nil, err
	}
	request, err := http.NewRequestWithContext(r.Context(), http.MethodPost, r.URL.Path, bytes.NewReader(body))
	if err != nil {
		return bind.Item{}, nil, err
	}
	request.Header.Set("Content-Type", "application/json")
	own := web.NewRequest(request)

	wire := Wire(kind.Inputs, operation)
	item := bind.Item{Kind: kind, Wire: wire}
	var rules []validation.FieldRules
	var validated []int
	for i, field := range kind.Inputs {
		column := field.Field.Column
		if !field.Writes(operation) || states.IsExcluded(column) {
			continue
		}
		validated = append(validated, i)
		spec, err := fieldRules(r, field, wire.Elem().Field(i), operation, states.IsRequired(column))
		if err != nil {
			return bind.Item{}, nil, err
		}
		rules = append(rules, spec)
		if _, sent := values[column]; sent {
			item.Written = append(item.Written, i)
		}
	}
	failed := own.ValidateInto(wire.Interface(), rules...)
	failed = Items(own, kind.Inputs, validated, wire, operation, failed)
	if failed == nil {
		return item, nil, nil
	}
	invalid, ok := errors.AsType[*web.InputError](failed)
	if !ok {
		return bind.Item{}, nil, failed
	}

	return item, invalid.Fields, nil
}

func cleaned(ctx context.Context, inputs []bind.Input, values map[string]any, operation schema.Operation) map[string]any {
	clean := make(map[string]any, len(values))
	for column, value := range values {
		clean[column] = value
	}
	for _, input := range inputs {
		value, sent := clean[input.Field.Column]
		if sent && input.Clean != nil && input.Writes(operation) {
			clean[input.Field.Column] = input.Clean(ctx, value)
		}
	}

	return clean
}

// A true, or any other value that isn't empty, that an earlier item of the same kind holds is an error on the later one.
func distinct(ctx context.Context, column string, items *bind.Items, list []any) validation.Errors {
	var invalid validation.Errors
	for k := range items.Kinds {
		kind := &items.Kinds[k]
		for i, field := range kind.Inputs {
			if !field.Distinct {
				continue
			}
			var seen []string
			for index, value := range list {
				item, ok := value.(bind.Item)
				if !ok || item.Kind != kind || !slices.Contains(item.Written, i) {
					continue
				}
				held := heldValues(item.Wire.Elem().Field(i))
				if slices.ContainsFunc(held, func(value string) bool { return slices.Contains(seen, value) }) {
					path := fmt.Sprintf("%s.%d.%s", column, index, field.Field.Column)
					if items.Blocks {
						path = fmt.Sprintf("%s.%d.data.%s", column, index, field.Field.Column)
					}
					invalid.Add(path, fmt.Sprintf("The %s field has a duplicate value.", field.AttributeIn(ctx)))
				}
				seen = append(seen, held...)
			}
		}
	}

	return invalid
}

func heldValues(value reflect.Value) []string {
	for value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return nil
		}
		value = value.Elem()
	}
	switch value.Kind() {
	case reflect.Bool:
		if !value.Bool() {
			return nil
		}
	case reflect.String:
		if strings.TrimSpace(value.String()) == "" {
			return nil
		}
	case reflect.Slice, reflect.Array:
		var held []string
		for i := range value.Len() {
			held = append(held, heldValues(value.Index(i))...)
		}
		return held
	}
	data, err := json.Marshal(value.Interface())
	if err != nil {
		return nil
	}

	return []string{string(data)}
}
