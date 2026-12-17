package validate

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"iter"
	"maps"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Choices checks what input, the form's submitted values by column, chooses
// in the selects among inputs whose options the server finds: those of a
// select that depends on other fields, against the options of their values,
// and those of a select that searches, against what it labels. stored is the
// record that an edit changes, nil on a create. An edit that keeps a choice
// isn't checked, since the options may have changed since.
func Choices(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	var invalid validation.Errors
	for _, check := range []func(context.Context, []bind.Input, map[string]any, schema.ResourceRecord) error{dependentOptions, searchResults} {
		err := check(ctx, inputs, input, stored)
		if failed, ok := errors.AsType[*web.InputError](err); ok {
			invalid = append(invalid, failed.Fields...)
		} else if err != nil {
			return err
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

func dependentOptions(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	current := func(column string) (any, bool) {
		if value, ok := input[column]; ok {
			return value, true
		}
		var value any
		if start, ok := stored[column]; ok && json.Unmarshal(start, &value) == nil {
			return value, true
		}
		return nil, false
	}
	kept := func(column string) bool {
		value, sent := input[column]
		if !sent {
			return true
		}
		var was any
		start, ok := stored[column]
		return ok && json.Unmarshal(start, &was) == nil && slices.Equal(OptionValues(was), OptionValues(value))
	}
	dependent := func(field bind.Input) bool {
		return field.Options != nil && field.Related == nil && len(field.Parents) > 0
	}
	var invalid validation.Errors
	check := func(field bind.Input, key string, chosen, parents []string) error {
		options, err := field.Options(ctx, bind.OptionsQuery{Parents: parents})
		if err != nil {
			return err
		}
		offered := func(value string) bool {
			return slices.ContainsFunc(options, func(option schema.SelectOption) bool { return option.Value == value })
		}
		if slices.ContainsFunc(chosen, func(value string) bool { return !offered(value) }) {
			message := "The selected :attribute is invalid."
			if custom, ok := field.MessagesIn(ctx)["in"]; ok {
				message = custom
			}
			invalid.Add(key, strings.ReplaceAll(message, ":attribute", field.AttributeIn(ctx)))
		}
		return nil
	}
	for _, field := range inputs {
		if !dependent(field) {
			continue
		}
		value, _ := current(field.Field.Column)
		chosen := OptionValues(value)
		if len(chosen) == 0 {
			continue
		}
		parents := make([]string, len(field.Parents))
		keeps := stored != nil && kept(field.Field.Column)
		for i, parent := range field.Parents {
			if value, ok := current(parent); ok {
				parents[i] = optionText(value)
			}
			keeps = keeps && kept(parent)
		}
		if keeps {
			continue
		}
		if err := check(field, field.Field.Column, chosen, parents); err != nil {
			return err
		}
	}
	was := decoded(stored)
	held := itemFields(inputs, was, nil, "", "")
	for _, item := range itemFields(inputs, input, was, "", "") {
		chosen := OptionValues(item.values[item.field.Field.Column])
		if !dependent(item.field) || len(chosen) == 0 || slices.ContainsFunc(held, item.isKeptFrom) {
			continue
		}
		parents := make([]string, len(item.field.Parents))
		for i, parent := range item.field.Parents {
			parents[i] = optionText(item.value(parent))
		}
		if err := check(item.field, item.key, chosen, parents); err != nil {
			return err
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

// Submitted returns values, the input of a form by column, without what the
// form doesn't submit, as states says: a field that an expression hides or
// disables, or that the user may not write, and those of an item of its
// lists.
func Submitted(ctx context.Context, inputs []bind.Input, values map[string]any, states bind.States, operation schema.Operation) (map[string]any, error) {
	submitted := maps.Clone(values)
	maps.DeleteFunc(submitted, func(column string, _ any) bool { return states.IsExcluded(column) })
	for _, list := range inputs {
		if list.Items == nil {
			continue
		}
		column := list.Field.Column
		items := slices.Collect(second(list.Items.In(column, submitted[column])))
		if len(items) == 0 {
			continue
		}
		var access bind.Access
		if list.Children != nil {
			var err error
			if access, err = bind.ResolveAccess(ctx, list.Children.Inputs); err != nil {
				return nil, err
			}
		}
		kept := slices.Clone(items)
		for i, item := range items {
			own, block, data := itemValues(list.Items, item)
			kind, ok := list.Items.Kind(block)
			if !ok {
				continue
			}
			shown, _, _ := bind.ResolveStates(kind.Inputs, own, operation, access)
			own, err := Submitted(ctx, kind.Inputs, own, shown, operation)
			if err != nil {
				return nil, err
			}
			kept[i] = own
			if data {
				kept[i] = map[string]any{"type": block, "data": own}
			}
		}
		if submitted[column] = kept; list.Items.One {
			submitted[column] = kept[0]
		}
	}

	return submitted, nil
}

// An itemField is a field of an item of a repeater or a builder. Its path leaves out the positions of the items that
// hold it, which its key has, as an error's does. An item that is a related record keeps the values that it leaves out.
type itemField struct {
	field          bind.Input
	path, key      string
	values, record map[string]any
}

func (f itemField) value(column string) any {
	if value, ok := f.values[column]; ok {
		return value
	}

	return f.record[column]
}

// A reorder moves an item, so an item keeps its choice from any of the record's.
func (f itemField) isKeptFrom(stored itemField) bool {
	if stored.path != f.path {
		return false
	}

	return !slices.ContainsFunc(append([]string{f.field.Field.Column}, f.field.Parents...), func(name string) bool {
		return !slices.Equal(OptionValues(stored.value(name)), OptionValues(f.value(name)))
	})
}

func itemFields(inputs []bind.Input, values, stored map[string]any, path, key string) []itemField {
	var found []itemField
	for _, list := range inputs {
		if list.Items == nil {
			continue
		}
		name := list.Field.Column
		for itemPath, item := range list.Items.In(name, values[name]) {
			own, block, data := itemValues(list.Items, item)
			kind, ok := list.Items.Kind(block)
			if !ok {
				continue
			}
			kindPath, itemKey := path+name+"."+block+".", key+itemPath+"."
			if data {
				itemKey += "data."
			}
			record := relatedRecord(list, own, stored)
			for _, field := range kind.Inputs {
				found = append(found, itemField{field: field, path: kindPath + field.Field.Column, key: itemKey + field.Field.Column, values: own, record: record})
			}
			found = append(found, itemFields(kind.Inputs, own, record, kindPath, itemKey)...)
		}
	}

	return found
}

func relatedRecord(list bind.Input, item, stored map[string]any) map[string]any {
	if list.Children == nil {
		return nil
	}
	if list.Items.One {
		record, _ := stored[list.Field.Column].(map[string]any)
		return record
	}
	records, _ := stored[list.Field.Column].([]any)
	for _, each := range records {
		record, _ := each.(map[string]any)
		if key := list.Children.KeyOf(record); key != "" && key == list.Children.KeyOf(item) {
			return record
		}
	}

	return nil
}

func decoded(stored schema.ResourceRecord) map[string]any {
	values := map[string]any{}
	for column, raw := range stored {
		var value any
		if json.Unmarshal(raw, &value) == nil {
			values[column] = value
		}
	}

	return values
}

// OptionValues returns the options that value, a select's JSON value, chooses:
// those of a list, or the one that it is.
func OptionValues(value any) []string {
	list, ok := value.([]any)
	if !ok {
		list = []any{value}
	}
	var values []string
	for _, item := range list {
		if text := optionText(item); text != "" {
			values = append(values, text)
		}
	}

	return values
}

func optionText(value any) string {
	switch value := value.(type) {
	case nil:
		return ""
	case string:
		return value
	case float64:
		return strconv.FormatFloat(value, 'f', -1, 64)
	default:
		return fmt.Sprint(value)
	}
}

// The search may no longer label a choice that the stored record already holds.
func searchResults(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	var invalid validation.Errors
	check := func(field bind.Input, key string, value, was any) error {
		chosen := OptionValues(value)
		if len(chosen) == 0 || stored != nil && slices.Equal(OptionValues(was), chosen) {
			return nil
		}
		labelled, err := field.OptionLabels(ctx, chosen)
		if err != nil {
			return err
		}
		for _, value := range chosen {
			if !slices.ContainsFunc(labelled, func(option schema.SelectOption) bool { return option.Value == value }) {
				message := "The selected :attribute is invalid."
				if custom, ok := field.MessagesIn(ctx)["in"]; ok {
					message = custom
				}
				invalid.Add(key, strings.ReplaceAll(message, ":attribute", field.AttributeIn(ctx)))
				return nil
			}
		}
		return nil
	}
	var walk func(inputs []bind.Input, values, kept map[string]any, prefix string) error
	walk = func(inputs []bind.Input, values, kept map[string]any, prefix string) error {
		for _, field := range inputs {
			name := field.Field.Column
			value, sent := values[name]
			if !sent {
				continue
			}
			if field.SearchResults {
				if err := check(field, prefix+name, value, kept[name]); err != nil {
					return err
				}
				continue
			}
			if field.Items == nil {
				continue
			}
			keptItems := slices.Collect(second(field.Items.In(name, kept[name])))
			i := -1
			for itemPath, item := range field.Items.In(name, value) {
				i++
				fields, block, data := itemValues(field.Items, item)
				kind, ok := field.Items.Kind(block)
				if !ok {
					continue
				}
				var keeps map[string]any
				if i < len(keptItems) {
					if storedValues, storedBlock, _ := itemValues(field.Items, keptItems[i]); storedBlock == block {
						keeps = storedValues
					}
				}
				path := prefix + itemPath + "."
				if data {
					path += "data."
				}
				if err := walk(kind.Inputs, fields, keeps, path); err != nil {
					return err
				}
			}
		}
		return nil
	}
	if err := walk(inputs, input, decoded(stored), ""); err != nil {
		return err
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

func second[K, V any](pairs iter.Seq2[K, V]) iter.Seq[V] {
	return func(yield func(V) bool) {
		for _, value := range pairs {
			if !yield(value) {
				return
			}
		}
	}
}

func itemValues(items *bind.Items, item any) (map[string]any, string, bool) {
	values, _ := item.(map[string]any)
	if !items.Blocks {
		return values, "", false
	}
	block, _ := values["type"].(string)
	data, _ := values["data"].(map[string]any)

	return data, block, true
}
