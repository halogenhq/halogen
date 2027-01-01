package validate

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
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
		if most := input.Items.MaxItemsForProcessing; most != nil && len(list) > *most {
			return web.Errorf(http.StatusRequestEntityTooLarge, "The `%s` field processes at most %d items.", input.Field.Column, *most)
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
		invalid, bag = onFields(ctx, inputs, input.Fields), input.Bag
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
// a point's location.lng, are the field's. A field whose value fails as one,
// such as a key-value field's pairs, fails once, as invalid, and one that
// chooses several records fails once for those that are no key.
func onFields(ctx context.Context, inputs []bind.Input, failed validation.Errors) validation.Errors {
	var invalid validation.Errors
	for _, failure := range failed {
		column, under, nested := strings.Cut(failure.Field, ".")
		member, _, _ := strings.Cut(under, ".")
		whole := slices.IndexFunc(inputs, func(input bind.Input) bool { return input.Field.Column == column && input.Whole })
		choice := slices.IndexFunc(inputs, func(input bind.Input) bool {
			return input.Field.Column == column && input.Related != nil && input.Items == nil
		})
		if nested && (whole >= 0 || choice >= 0) {
			if !slices.ContainsFunc(invalid, func(failure validation.FieldError) bool { return failure.Field == column }) {
				if whole >= 0 {
					invalid.Add(column, messages.Attribute(messages.Message(ctx, "validation.invalid"), inputs[whole].AttributeIn(ctx)))
				} else {
					invalid.Add(column, unoffered(ctx, inputs[choice]))
				}
			}
			continue
		}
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
		invalid.Add(column, messages.Attribute(messages.Message(ctx, "validation.invalid"), field.AttributeIn(ctx)))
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
	// A join row has no key of its own: the owner and the related record name it.
	if field.Children != nil {
		item.Key = field.Children.KeyOf(values)
	}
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
			invalid.Add(path, messages.Attribute(strings.ReplaceAll(messages.Message(ctx, "validation.item"), ":position", strconv.Itoa(index+1)), attribute))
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
		if most := kind.MaxItems; most != nil && counts[kind.Block] > *most {
			message := strings.NewReplacer(":max", strconv.Itoa(*most), ":label", kind.Label.Message(ctx))
			invalid.Add(column, messages.Attribute(message.Replace(messages.Choice(ctx, "validation.max_blocks", *most)), attribute))
		}
	}
	for _, failure := range distinct(ctx, column, items, list) {
		invalid.Add(failure.Field, failure.Messages[0])
	}

	return invalid, nil
}

type aroundKey struct{}

// withAround returns ctx, under which an item validates by what it reads of the form around it, as [bind.Around] says.
func withAround(ctx context.Context, around map[string]any) context.Context {
	return context.WithValue(ctx, aroundKey{}, around)
}

// itemStates resolves the conditions of an item over its values and around, which stands for whatever a client sent
// under its names, and returns what the item's own lists read of it.
func itemStates(kind *bind.ItemKind, values, around map[string]any, operation schema.Operation, access bind.Access) (bind.States, map[string]any) {
	read := maps.Clone(values)
	if read == nil {
		read = map[string]any{}
	}
	maps.DeleteFunc(read, func(name string, _ any) bool { return strings.HasPrefix(name, bind.Outer) })
	maps.Copy(read, around)
	states, _, _ := bind.ResolveStates(kind.Inputs, read, operation, access)

	return states, bind.Around(kind.Inputs, read, states)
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
	switch {
	case field.Children != nil:
		return bind.ResolveAccess(ctx, field.Children.Inputs)
	case field.JoinRow, field.JoinRows != nil:
		return bind.ResolveAccess(ctx, field.Items.Kinds[0].Inputs)
	}

	return bind.Access{}, nil
}

// Laravel Go gathers nested rules only from a type of its own, so each item validates as a request's body (LG2).
func validateItem(ctx context.Context, kind *bind.ItemKind, values map[string]any, operation schema.Operation, access bind.Access) (bind.Item, validation.Errors, error) {
	values = maps.Clone(values)
	clean(ctx, kind.Inputs, values, operation)
	around, _ := ctx.Value(aroundKey{}).(map[string]any)
	states, inner := itemStates(kind, values, around, operation, access)
	checked, failed := Form{Inputs: kind.Inputs, Operation: operation}.bound(withAround(ctx, inner), values, values, states, nil, Precognition{})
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
				value := item.Wire.Elem().Field(i)
				held := heldValues(value)
				if field.Day {
					held = heldDay(value)
				}
				if slices.ContainsFunc(held, func(value string) bool { return slices.Contains(seen, value) }) {
					path := fmt.Sprintf("%s.%d.%s", column, index, field.Field.Column)
					if items.Blocks {
						path = fmt.Sprintf("%s.%d.data.%s", column, index, field.Field.Column)
					}
					invalid.Add(path, messages.Attribute(messages.Message(ctx, "validation.distinct"), field.AttributeIn(ctx)))
				}
				seen = append(seen, held...)
			}
		}
	}

	return invalid
}

func heldDay(value reflect.Value) []string {
	value = reflect.Indirect(value)
	if !value.IsValid() {
		return nil
	}
	switch held := value.Interface().(type) {
	case time.Time:
		return []string{held.UTC().Format(time.DateOnly)}
	case string:
		// A wall time starts with its day.
		return []string{held[:min(len(held), len(time.DateOnly))]}
	}

	return nil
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
