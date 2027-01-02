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
	"sync"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// Choices checks what input, the form's submitted values by column, chooses
// in the selects among inputs whose options the server finds: those of a
// select that depends on other fields, against the options of their values,
// those of a select that searches, against what it labels, the tags of an
// input that takes only those that it suggests, and the key of a
// polymorphic relationship, against the records of its type. stored is the
// record that an edit changes, nil on a create. An edit that keeps a choice
// isn't checked, since the options may have changed since.
func Choices(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	var invalid validation.Errors
	for _, check := range []func(context.Context, []bind.Input, map[string]any, schema.ResourceRecord) error{dependentOptions, searchResults, newTags, morphs} {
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

type keptKey struct{}

// withKept returns ctx, under which the fields of form keep what its record holds, as [Kept] says.
func withKept(ctx context.Context, form Form) context.Context {
	return context.WithValue(ctx, keptKey{}, sync.OnceValue(func() map[string][]string {
		if form.Operation == schema.OperationCreate {
			return nil
		}
		was, held := decoded(form.Stored), map[string][]string{}
		for _, input := range form.Inputs {
			held[input.Field.Column] = OptionValues(was[input.Field.Column])
		}
		for _, item := range itemFields(form.Inputs, was, nil, valueIn(was), "", "") {
			// The path of a list whose items are of one kind has an empty block.
			path := strings.ReplaceAll(item.path, "..", ".")
			held[path] = append(held[path], OptionValues(item.values[item.field.Field.Column])...)
		}
		return held
	}))
}

// Kept returns the options that the record under edit holds in the field at column of the form that ctx validates, which a
// save may write again though their options are disabled or gone. An item may move, so its field keeps what any item of its
// list holds.
func Kept(ctx context.Context, column string) []string {
	held, ok := ctx.Value(keptKey{}).(func() map[string][]string)
	if !ok {
		return nil
	}
	if path := ItemsPath(ctx); path != "" {
		column = path + "." + column
	}

	return held()[column]
}

// What a write makes of a record's values: those that it sends, and the record's in place of those that it leaves out.
type changes struct {
	input  map[string]any
	stored schema.ResourceRecord
}

func (c changes) current(column string) (any, bool) {
	if value, ok := c.input[column]; ok {
		return value, true
	}
	var value any
	if start, ok := c.stored[column]; ok && json.Unmarshal(start, &value) == nil {
		return value, true
	}

	return nil, false
}

func (c changes) value(column string) any {
	value, _ := c.current(column)

	return value
}

func (c changes) kept(column string) bool {
	value, sent := c.input[column]
	if !sent {
		return true
	}
	var was any
	start, ok := c.stored[column]

	return ok && json.Unmarshal(start, &was) == nil && slices.Equal(OptionValues(was), OptionValues(value))
}

type offersKey struct{}

// Offers reports whether key is of a record that a type of a polymorphic
// relationship offers the user on ctx, such as one of its resource's scope.
type Offers func(ctx context.Context, of bind.MorphType, key string) (bool, error)

// WithOffers returns ctx, under which [Choices] checks the key of each
// polymorphic relationship with offers, in place of any record of its type.
func WithOffers(ctx context.Context, offers Offers) context.Context {
	return context.WithValue(ctx, offersKey{}, offers)
}

func offered(ctx context.Context, of bind.MorphType, key string) (bool, error) {
	if offers, ok := ctx.Value(offersKey{}).(Offers); ok {
		return offers(ctx, of, key)
	}
	labels, err := of.Records.Labels(ctx, nil, []string{key})

	return len(labels) > 0, err
}

func unoffered(ctx context.Context, field bind.Input) string {
	message := messages.Message(ctx, "validation.exists")
	if custom, ok := field.MessagesIn(ctx)["exists"]; ok {
		message = custom
	}

	return messages.Attribute(message, field.AttributeIn(ctx))
}

// The type and the key make one choice, so a write that changes either checks both. An item keeps its choice from
// any of the record's items.
func morphs(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	made := changes{input: input, stored: stored}
	var invalid validation.Errors
	check := func(field bind.Input, at string, key, kind any) error {
		keys, name := OptionValues(key), optionText(kind)
		if len(keys) == 0 && name == "" {
			return nil
		}
		allowed := false
		of := slices.IndexFunc(field.Morph.Types, func(of bind.MorphType) bool { return of.Name == name })
		if of >= 0 && len(keys) == 1 {
			var err error
			if allowed, err = offered(ctx, field.Morph.Types[of], keys[0]); err != nil {
				return err
			}
		}
		if !allowed {
			invalid.Add(at, unoffered(ctx, field))
		}
		return nil
	}
	for _, field := range inputs {
		if field.Morph == nil {
			continue
		}
		column, kindColumn := field.Field.Column, field.Morph.Kind.Column
		if stored != nil && made.kept(column) && made.kept(kindColumn) {
			continue
		}
		key, _ := made.current(column)
		kind, _ := made.current(kindColumn)
		if err := check(field, column, key, kind); err != nil {
			return err
		}
	}
	was := decoded(stored)
	held := itemFields(inputs, was, nil, valueIn(was), "", "")
	for _, item := range itemFields(inputs, input, was, made.value, "", "") {
		field := item.field
		if field.Morph == nil || slices.ContainsFunc(held, item.isKeptFrom) {
			continue
		}
		if err := check(field, item.key, item.value(field.Field.Column), item.value(field.Morph.Kind.Column)); err != nil {
			return err
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

func dependentOptions(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	made := changes{input: input, stored: stored}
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
			message := messages.Message(ctx, "validation.in")
			if custom, ok := field.MessagesIn(ctx)["in"]; ok {
				message = custom
			}
			invalid.Add(key, messages.Attribute(message, field.AttributeIn(ctx)))
		}
		return nil
	}
	for _, field := range inputs {
		if !dependent(field) {
			continue
		}
		value, _ := made.current(field.Field.Column)
		chosen := OptionValues(value)
		if len(chosen) == 0 {
			continue
		}
		parents := make([]string, len(field.Parents))
		keeps := stored != nil && made.kept(field.Field.Column)
		for i, parent := range field.Parents {
			if value, ok := made.current(parent); ok {
				parents[i] = optionText(value)
			}
			keeps = keeps && made.kept(parent)
		}
		if keeps {
			continue
		}
		if err := check(field, field.Field.Column, chosen, parents); err != nil {
			return err
		}
	}
	was := decoded(stored)
	held := itemFields(inputs, was, nil, valueIn(was), "", "")
	items := itemFields(inputs, input, was, made.value, "", "")
	// Changing a field of the form checks the items that read it, sent or not.
	for _, list := range inputs {
		column := list.Field.Column
		if _, sent := input[column]; !sent && bind.ReadsAround(list) {
			items = append(items, itemFields([]bind.Input{list}, was, was, made.value, "", "")...)
		}
	}
	for _, item := range items {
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
// lists, which read around of it.
func Submitted(ctx context.Context, inputs []bind.Input, values, around map[string]any, states bind.States, operation schema.Operation) (map[string]any, error) {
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
			shown, inner := itemStates(kind, own, around, operation, access)
			own, err := Submitted(ctx, kind.Inputs, own, inner, shown, operation)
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
	// The value that the form around the item has under a name.
	around func(name string) any
}

func (f itemField) value(column string) any {
	if outer, ok := strings.CutPrefix(column, bind.Outer); ok {
		return f.around(outer)
	}
	if value, ok := f.values[column]; ok {
		return value
	}

	return f.record[column]
}

// A reorder moves an item, so an item keeps its choice from any of the record's. A polymorphic relationship's key
// keeps it with its type.
func (f itemField) isKeptFrom(stored itemField) bool {
	if stored.path != f.path {
		return false
	}
	columns := append([]string{f.field.Field.Column}, f.field.Parents...)
	if f.field.Morph != nil {
		columns = append(columns, f.field.Morph.Kind.Column)
	}

	return !slices.ContainsFunc(columns, func(name string) bool {
		return !slices.Equal(OptionValues(stored.value(name)), OptionValues(f.value(name)))
	})
}

func valueIn(values map[string]any) func(name string) any {
	return func(name string) any { return values[name] }
}

func itemFields(inputs []bind.Input, values, stored map[string]any, around func(name string) any, path, key string) []itemField {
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
			of := itemField{values: own, record: record, around: around}
			for _, field := range kind.Inputs {
				item := of
				item.field, item.path, item.key = field, kindPath+field.Field.Column, itemKey+field.Field.Column
				found = append(found, item)
			}
			found = append(found, itemFields(kind.Inputs, own, record, of.value, kindPath, itemKey)...)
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
		labelled, err := field.OptionLabels(ctx, nil, chosen)
		if err != nil {
			return err
		}
		for _, value := range chosen {
			if !slices.ContainsFunc(labelled, func(option schema.SelectOption) bool { return option.Value == value }) {
				message := messages.Message(ctx, "validation.in")
				if custom, ok := field.MessagesIn(ctx)["in"]; ok {
					message = custom
				}
				invalid.Add(key, messages.Attribute(message, field.AttributeIn(ctx)))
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

// newTags refuses each tag that its input neither suggests nor the record holds, from a user who may add no other. An
// item may move, so a tag is held when any of the record's items at its place holds it.
func newTags(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	var invalid validation.Errors
	var walk func(inputs []bind.Input, values map[string]any, kept []map[string]any, prefix string) error
	walk = func(inputs []bind.Input, values map[string]any, kept []map[string]any, prefix string) error {
		for _, field := range inputs {
			name := field.Field.Column
			value, sent := values[name]
			if !sent {
				continue
			}
			if field.Tags != nil {
				refused, err := refusedTags(ctx, field, value, kept)
				if err != nil {
					return err
				}
				message := messages.Attribute(messages.Message(ctx, "validation.in"), field.AttributeIn(ctx))
				for _, at := range refused {
					invalid.Add(prefix+name+"."+strconv.Itoa(at), message)
				}
				continue
			}
			if field.Items == nil {
				continue
			}
			held := map[string][]map[string]any{}
			for _, record := range kept {
				for _, item := range field.Items.In(name, record[name]) {
					itsValues, block, _ := itemValues(field.Items, item)
					held[block] = append(held[block], itsValues)
				}
			}
			for itemPath, item := range field.Items.In(name, value) {
				itsValues, block, data := itemValues(field.Items, item)
				kind, ok := field.Items.Kind(block)
				if !ok {
					continue
				}
				path := prefix + itemPath + "."
				if data {
					path += "data."
				}
				if err := walk(kind.Inputs, itsValues, held[block], path); err != nil {
					return err
				}
			}
		}
		return nil
	}
	if err := walk(inputs, input, []map[string]any{decoded(stored)}, ""); err != nil {
		return err
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

// refusedTags returns the places in value of the tags that field takes from no user like ctx's: none of its suggestions
// nor of the tags that one of kept, the record's values, holds.
func refusedTags(ctx context.Context, field bind.Input, value any, kept []map[string]any) ([]int, error) {
	takesNew, err := field.Tags.TakesNew(ctx)
	if err != nil || takesNew {
		return nil, err
	}
	known := slices.Clone(field.Tags.Suggested)
	for _, record := range kept {
		held, err := formatted(field, record[field.Field.Column])
		if err != nil {
			return nil, err
		}
		known = append(known, OptionValues(held)...)
	}
	sent, _ := value.([]any)
	unknown := func() map[int]string {
		tags := map[int]string{}
		for at, tag := range sent {
			if text := optionText(tag); text != "" && !slices.Contains(known, text) {
				tags[at] = text
			}
		}
		return tags
	}
	asked := unknown()
	if len(asked) == 0 {
		return nil, nil
	}
	if field.OptionLabels != nil {
		found, err := field.OptionLabels(ctx, nil, slices.Collect(maps.Values(asked)))
		if err != nil {
			return nil, err
		}
		for _, option := range found {
			known = append(known, option.Value)
		}
		asked = unknown()
	}

	return slices.Sorted(maps.Keys(asked)), nil
}

// formatted returns stored, what a record holds of field, as the form shows it: the list of the tags that a text joins.
func formatted(field bind.Input, stored any) (any, error) {
	if field.Format == nil {
		return stored, nil
	}
	encoded, err := json.Marshal(stored)
	if err != nil {
		return nil, err
	}
	if encoded, err = field.Format(encoded); err != nil {
		return nil, err
	}
	var value any
	if err := json.Unmarshal(encoded, &value); err != nil {
		return nil, err
	}

	return value, nil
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
