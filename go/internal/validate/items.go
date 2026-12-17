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

// ItemsForProcessing fails with a 413 when values, the input of a request or
// a record that a page shows, by column, holds more items in one of the
// lists of inputs than the list processes, whether the list is a field's or
// another list's item's, before anything reads them.
func ItemsForProcessing(inputs []bind.Input, values map[string]any) error {
	for _, input := range inputs {
		if input.Items == nil {
			continue
		}
		list, _ := values[input.Field.Column].([]any)
		if most := input.Items.MaxItemsForProcessing; most > 0 && len(list) > most {
			return web.Errorf(http.StatusRequestEntityTooLarge, "The `%s` field processes at most %d items.", input.Field.Column, most)
		}
		for _, value := range input.Items.In(input.Field.Column, values[input.Field.Column]) {
			item, _ := value.(map[string]any)
			block := ""
			if input.Items.Blocks {
				block, _ = item["type"].(string)
				item, _ = item["data"].(map[string]any)
			}
			if kind, known := input.Items.Kind(block); known {
				if err := ItemsForProcessing(kind.Inputs, item); err != nil {
					return err
				}
			}
		}
	}

	return nil
}

// items validates the items of the lists among inputs that wire, the input bound to Wire(inputs, operation), holds, of the
// inputs at validated alone. Each item passes the rules of its form's fields over its own values, which also decide its
// expressions, and takes the place of its values in the list as a [bind.Item], which the list's Dehydrate writes. A list's
// errors join failed, the failure of the input's own rules: an item's under its path, such as speakers.1.name, or a
// block's under its data, as sections.2.data.title; an item that isn't an object, or a block of no type the list declares,
// under its path; and a list over a type of block's most under the list. A distinct field's value that an earlier item
// holds fails on the later item. An item of a related record carries its key, and leaves out the fields that the user may
// not write.
func items(ctx context.Context, inputs []bind.Input, validated []int, wire reflect.Value, operation schema.Operation, failed error) error {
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
		var listed validation.Errors
		var err error
		if field.Items.One {
			listed, err = validateRelated(ctx, field, wire.Elem().Field(i), operation)
		} else {
			// A list that failed to bind binds as none.
			list, _ := wire.Elem().Field(i).Interface().([]any)
			listed, err = validateList(ctx, field, list, operation)
		}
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

// The values of a related record's layout fail under the layout's name, as customer.email. None are as empty ones, so
// that what the record requires fails there too.
func validateRelated(ctx context.Context, field bind.Input, value reflect.Value, operation schema.Operation) (validation.Errors, error) {
	var invalid validation.Errors
	column := field.Field.Column
	values, ok := value.Interface().(map[string]any)
	if !ok && !value.IsNil() {
		invalid.Add(column, fmt.Sprintf("The %s field is invalid.", field.AttributeIn(ctx)))
		return invalid, nil
	}
	access, err := itemAccess(ctx, field)
	if err != nil {
		return nil, err
	}
	item, failed, err := validateItem(context.WithValue(ctx, itemsPathKey{}, column), &field.Items.Kinds[0], values, operation, access)
	if err != nil {
		return nil, err
	}
	item.Key = field.Children.KeyOf(values)
	value.Set(reflect.ValueOf(item))
	for _, failure := range failed {
		for _, message := range failure.Messages {
			invalid.Add(column+"."+failure.Field, message)
		}
	}

	return invalid, nil
}

func validateList(ctx context.Context, field bind.Input, list []any, operation schema.Operation) (validation.Errors, error) {
	column, items := field.Field.Column, field.Items
	attribute := field.AttributeIn(ctx)
	access, err := itemAccess(ctx, field)
	if err != nil {
		return nil, err
	}
	within := column
	if outer := ItemsPath(ctx); outer != "" {
		within = outer + "." + column
	}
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
		in := within
		if items.Blocks {
			in += "." + kind.Block
		}
		item, failed, err := validateItem(context.WithValue(ctx, itemsPathKey{}, in), kind, values, operation, access)
		if err != nil {
			return nil, err
		}
		if field.Children != nil {
			item.Key = field.Children.KeyOf(values)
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
			invalid.Add(column, fmt.Sprintf("The %s field holds at most %d %s %s.", attribute, kind.MaxItems, kind.Label.Message(ctx), blocks))
		}
	}
	for _, failure := range distinct(ctx, column, items, list) {
		invalid.Add(failure.Field, failure.Messages[0])
	}

	return invalid, nil
}

type itemsPathKey struct{}

// ItemsPath returns the path of the items whose fields ctx validates, as
// orders.items, or as sections.quote for a type of block, and nothing for a
// form's own fields.
func ItemsPath(ctx context.Context) string {
	path, _ := ctx.Value(itemsPathKey{}).(string)

	return path
}

// A JSON list with an item's field that the user may not write is read-only whole, so only related records have any left.
func itemAccess(ctx context.Context, field bind.Input) (bind.Access, error) {
	if field.Children == nil {
		return bind.Access{}, nil
	}

	return bind.ResolveAccess(ctx, field.Children.Inputs)
}

// Laravel for Go gathers nested rules only from a type of its own, so each item validates as a request's body (LG2).
func validateItem(ctx context.Context, kind *bind.ItemKind, values map[string]any, operation schema.Operation, access bind.Access) (bind.Item, validation.Errors, error) {
	values = cleaned(ctx, kind.Inputs, values, operation)
	states, _, _ := bind.ResolveStates(kind.Inputs, values, operation, access)
	r, err := bodyOf(ctx, values)
	if err != nil {
		return bind.Item{}, nil, err
	}
	checked, failed := Form{Inputs: kind.Inputs, Operation: operation}.bound(r, values, states, nil, Precognition{})
	item := bind.Item{Kind: kind, Wire: checked.Wire, Written: checked.Written}
	if failed == nil {
		return item, nil, nil
	}
	invalid, ok := errors.AsType[*web.InputError](failed)
	if !ok {
		return bind.Item{}, nil, failed
	}

	return item, invalid.Fields, nil
}

// The framework binds a request's body alone.
func bodyOf(ctx context.Context, values map[string]any) (*web.Request, error) {
	body, err := json.Marshal(values)
	if err != nil {
		return nil, err
	}
	request, err := http.NewRequestWithContext(ctx, http.MethodPost, "/", bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	request.Header.Set("Content-Type", "application/json")

	// The context of web.NewRequest carries a bare kernel's services, which would shadow the application's.
	return web.NewRequest(request).WithContext(ctx), nil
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
