package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"
)

// itemKey returns what the items of input's list of related records hold their record's key under, or "" for a list that
// a column holds and for one record.
func itemKey(input bind.Input) string {
	switch {
	case input.JoinRows != nil:
		return input.JoinRows.Key
	case input.Children != nil && !input.Children.One():
		return input.Children.Key.Column
	}

	return ""
}

// keptAsKeys returns the values of input, a list of related records, with each record that the write left as it was as
// its key alone.
func keptAsKeys(input bind.Input, old, current jsontext.Value) (jsontext.Value, jsontext.Value) {
	if input.Children != nil && input.Children.One() {
		return inRecords(old, current, func(was, is schema.ResourceRecord) { keepAsKeys(input.Children.Inputs, was, is) })
	}
	key := itemKey(input)
	var was, is []schema.ResourceRecord
	if key == "" || json.Unmarshal(old, &was) != nil || json.Unmarshal(current, &is) != nil || was == nil || is == nil {
		return old, current
	}
	for i, before := range was {
		at := slices.IndexFunc(is, func(after schema.ResourceRecord) bool { return keyOf(after[key]) == keyOf(before[key]) })
		if at < 0 {
			continue
		}
		if maps.EqualFunc(before, is[at], bind.SameJSON) {
			was[i], is[at] = schema.ResourceRecord{key: before[key]}, schema.ResourceRecord{key: before[key]}
		} else if input.Children != nil {
			keepAsKeys(input.Children.Inputs, before, is[at])
		}
	}

	return encodedOr(was, old), encodedOr(is, current)
}

func keepAsKeys(inputs []bind.Input, was, is schema.ResourceRecord) {
	for _, input := range inputs {
		name := input.Field.Column
		if was[name] != nil && is[name] != nil {
			was[name], is[name] = keptAsKeys(input, was[name], is[name])
		}
	}
}

func encodedOr(value any, or jsontext.Value) jsontext.Value {
	encoded, err := json.Marshal(value, json.Deterministic(true))
	if err != nil {
		return or
	}

	return encoded
}

// A listItem is an item of a list, or the record of a layout, with the form that its values fill.
type listItem struct {
	kind   *bind.ItemKind
	values schema.ResourceRecord
}

// itemsIn returns the items that raw, a value of input, holds.
func itemsIn(input bind.Input, raw jsontext.Value) []listItem {
	if input.Items == nil {
		return nil
	}
	items := make([]schema.ResourceRecord, 1)
	var into any = &items
	if input.Items.One {
		into = &items[0]
	}
	if json.Unmarshal(raw, into) != nil {
		return nil
	}
	var held []listItem
	for _, values := range items {
		block := ""
		if input.Items.Blocks {
			block = keyOf(values["type"])
			var data schema.ResourceRecord
			if json.Unmarshal(values["data"], &data) != nil {
				continue
			}
			values = data
		}
		if kind, ok := input.Items.Kind(block); ok && values != nil {
			held = append(held, listItem{kind, values})
		}
	}

	return held
}

// itemFields returns the fields that c, a list or a layout over a related record in the reader's form, has for its items,
// by block, "" for a repeater's and a layout's.
func itemFields(c schema.Component) map[string][]schema.Component {
	fields := map[string][]schema.Component{}
	of := func(block string, encoded jsontext.Value) {
		var children []schema.Component
		if json.Unmarshal(encoded, &children) == nil {
			own := &activityProjection{}
			own.collect(children)
			fields[block] = own.fields
		}
	}
	of("", c.Props["children"])
	var blocks []map[string]jsontext.Value
	_ = json.Unmarshal(c.Props["blocks"], &blocks)
	for _, block := range blocks {
		of(keyOf(block["name"]), block["children"])
	}

	return fields
}

// inForm returns raw, a value of input, as c, its field in the reader's form, shows it: of an item, its record's key and
// the fields of its form, and nothing else.
func inForm(c schema.Component, input bind.Input, raw jsontext.Value) jsontext.Value {
	if kind := raw.Kind(); input.Items == nil || kind != '[' && kind != '{' {
		return raw
	}
	fields, key := itemFields(c), itemKey(input)
	seen := func(block string, values schema.ResourceRecord) schema.ResourceRecord {
		kept := schema.ResourceRecord{}
		if value, ok := values[key]; ok && key != "" {
			kept[key] = value
		}
		kind, _ := input.Items.Kind(block)
		for _, field := range fields[block] {
			name := bind.FieldOf(field)
			own, ok := bind.InputAt(kind.Inputs, name)
			if value, held := values[name]; ok && held && (input.Items.One || !own.Password) {
				kept[name] = inForm(field, own, value)
			}
		}

		return kept
	}
	if input.Items.One {
		for _, item := range itemsIn(input, raw) {
			return encodedOr(seen("", item.values), masked)
		}
		return raw
	}
	shown := []any{}
	for _, item := range itemsIn(input, raw) {
		values := seen(item.kind.Block, item.values)
		if input.Items.Blocks {
			shown = append(shown, map[string]any{"type": item.kind.Block, "data": values})
		} else {
			shown = append(shown, values)
		}
	}

	return encodedOr(shown, masked)
}

// sameItems reports whether the reader sees nothing of what a write changed of c, a list.
func sameItems(c schema.Component, old, current jsontext.Value) bool {
	if bind.EditsRelated(c) || c.Props["children"] == nil && c.Props["blocks"] == nil {
		return false
	}
	list := func(value jsontext.Value) jsontext.Value {
		if value.Kind() == 'n' {
			return jsontext.Value("[]")
		}
		return value
	}

	return bind.SameJSON(list(old), list(current))
}

// itemKeysOf returns what the items of c, which input writes, and of the lists in them hold their record's key under, by
// the list's path.
func itemKeysOf(c schema.Component, input bind.Input, path string) map[string]string {
	if input.Items == nil {
		return nil
	}
	var keys map[string]string
	if key := itemKey(input); key != "" {
		keys = map[string]string{path: key}
	}
	for block, fields := range itemFields(c) {
		kind, ok := input.Items.Kind(block)
		if !ok {
			continue
		}
		for _, field := range fields {
			own, ok := bind.InputAt(kind.Inputs, bind.FieldOf(field))
			if !ok {
				continue
			}
			for place, key := range itemKeysOf(field, own, itemPath(path, block)+own.Field.Column) {
				if keys == nil {
					keys = map[string]string{}
				}
				keys[place] = key
			}
		}
	}

	return keys
}

func itemPath(path, block string) string {
	if block == "" {
		return path + "."
	}

	return path + "." + block + "."
}

// A choice is the keys of the records that a change names in one field, whose path is the field's in the form. Kind is
// the type of a polymorphic relationship's records.
type choice struct {
	path, kind string
	input      bind.Input
	keys       []string
}

type choices []*choice

func (c *choices) add(path, kind string, input bind.Input, keys []string) {
	if len(keys) == 0 {
		return
	}
	at := slices.IndexFunc(*c, func(of *choice) bool { return of.path == path && of.kind == kind })
	if at < 0 {
		*c, at = append(*c, &choice{path: path, kind: kind, input: input}), len(*c)
	}
	of := (*c)[at]
	for _, key := range keys {
		if !slices.Contains(of.keys, key) {
			of.keys = append(of.keys, key)
		}
	}
}

// read adds the records that the field of input at path names in record.
func (c *choices) read(path string, input bind.Input, record schema.ResourceRecord) {
	kind, raw := "", record[input.Field.Column]
	if input.Morph != nil {
		kind = keyOf(record[input.Morph.Kind.Column])
		if input = input.OfMorph(kind); input.Morph != nil {
			return
		}
	}
	if input.Related != nil && input.OptionLabels != nil {
		var value any
		if len(raw) > 0 && json.Unmarshal(raw, &value) == nil {
			c.add(path, kind, input, validate.OptionValues(value))
		}
		return
	}
	for _, item := range itemsIn(input, raw) {
		for _, field := range item.kind.Inputs {
			c.read(itemPath(path, item.kind.Block)+field.Field.Column, field, item.values)
		}
	}
}

// namedBy returns the records that a change of the field of input at path names, those of its earlier value first. What
// both values hold needs no name. The records beside the values hold the type of a polymorphic relationship.
func namedBy(path string, input bind.Input, old, current jsontext.Value, was, is schema.ResourceRecord) choices {
	var named choices
	old, current = apart(old, current)
	for _, side := range []struct {
		beside schema.ResourceRecord
		value  jsontext.Value
	}{{was, old}, {is, current}} {
		record := schema.ResourceRecord{}
		maps.Copy(record, side.beside)
		record[input.Field.Column] = side.value
		named.read(path, input, record)
	}

	return named
}

// apart returns two lists without the items that both hold, each as often as both hold it, and any other values as they
// are.
func apart(old, current jsontext.Value) (jsontext.Value, jsontext.Value) {
	var was, is []jsontext.Value
	if json.Unmarshal(old, &was) != nil || json.Unmarshal(current, &is) != nil || was == nil || is == nil {
		return old, current
	}
	without := func(items, others []jsontext.Value) []jsontext.Value {
		rest, left := []jsontext.Value{}, slices.Clone(others)
		for _, item := range items {
			if at := slices.IndexFunc(left, func(other jsontext.Value) bool { return bind.SameJSON(item, other) }); at < 0 {
				rest = append(rest, item)
			} else {
				left = slices.Delete(left, at, at+1)
			}
		}
		return rest
	}

	return encodedOr(without(was, is), old), encodedOr(without(is, was), current)
}

type writtenRecordKey struct{}

// withWritten returns ctx for the event of a write of record, whose entry in the log names the records that it relates.
func withWritten(ctx context.Context, record any) context.Context {
	return context.WithValue(ctx, writtenRecordKey{}, record)
}

// loggedChanges returns changes, those of a write of a record of r, as the log keeps them: each related record that the
// write left as it was as its key alone, and with the titles of the records that they name, as the writer's form shows
// them.
func (r *resource) loggedChanges(ctx context.Context, changes []FieldChange) ([]FieldChange, error) {
	inputs, kept := r.loggedInputs(), slices.Clone(changes)
	was, is := schema.ResourceRecord{}, schema.ResourceRecord{}
	for _, side := range []schema.ResourceRecord{was, is} {
		if err := addKinds(ctx, inputs, side); err != nil {
			return nil, err
		}
	}
	for _, change := range changes {
		if change.Label == "" {
			was[change.Field], is[change.Field] = change.Old, change.New
		}
	}
	for i := range kept {
		change := &kept[i]
		input, ok := bind.InputAt(inputs, change.Field)
		if !ok || change.Label != "" {
			continue
		}
		change.Old, change.New = keptAsKeys(input, change.Old, change.New)
		for _, named := range namedBy(change.Field, input, change.Old, change.New, was, is) {
			options, err := optionsOf(ctx, named.input, named.keys)
			if err != nil {
				return nil, err
			}
			for _, option := range options {
				title := schema.SelectOption{Value: option.Value, Label: option.Label}
				if named.kind != "" {
					title.Parent = new(named.kind)
				}
				if change.Labels == nil {
					change.Labels = map[string][]schema.SelectOption{}
				}
				change.Labels[named.path] = append(change.Labels[named.path], title)
			}
		}
	}

	return kept, nil
}

// loggedInputs returns the fields of r's form, then those of its record pages.
func (r *resource) loggedInputs() []bind.Input {
	inputs := slices.Clip(r.resolved.inputs)
	for _, page := range r.recordPages() {
		inputs = append(inputs, page.inputs...)
	}

	return inputs
}

// addKinds adds the types of the polymorphic relationships of the record that the write on ctx left.
func addKinds(ctx context.Context, inputs []bind.Input, into schema.ResourceRecord) error {
	written := ctx.Value(writtenRecordKey{})
	if written == nil || !slices.ContainsFunc(inputs, func(input bind.Input) bool { return input.Morph != nil }) {
		return nil
	}
	attributes, err := wire.Record(written)
	if err != nil {
		return err
	}
	for _, input := range inputs {
		if input.Morph != nil {
			into[input.Morph.Kind.Column] = attributes[input.Morph.Kind.Column]
		}
	}

	return nil
}

// A shownChange is a change of an entry as the reader sees it, with the entry.
type shownChange struct {
	*schema.ActivityChange
	entry Activity
}

func shownChanges(entry Activity, changes []schema.ActivityChange) []shownChange {
	shown := make([]shownChange, len(changes))
	for i := range changes {
		shown[i] = shownChange{&changes[i], entry}
	}

	return shown
}

type titleKey struct{ path, kind, key string }

// name gives the changes that the reader sees the titles of the records that they name, in a query or two for each field
// that names some. The title of a record that they may not list stays out, so its key shows.
func (pr *activityProjection) name(ctx context.Context, changes []shownChange) error {
	named, all := make([]choices, len(changes)), choices{}
	for i, change := range changes {
		_, input, ok := bind.Find(pr.inputs, change.Field)
		if manager, linked := pr.managers[change.Field]; linked {
			input = manager.input
		} else if !ok || change.Component == nil {
			continue
		}
		was, is := change.beside(input)
		named[i] = namedBy(change.Field, input, change.Old, change.New, was, is)
		for _, of := range named[i] {
			all.add(of.path, of.kind, of.input, of.keys)
		}
	}
	titles, gone := map[titleKey]string{}, map[titleKey]bool{}
	for _, of := range all {
		options, err := optionsOf(ctx, of.input, of.keys)
		if err != nil {
			return err
		}
		for _, option := range options {
			titles[titleKey{of.path, of.kind, option.Value}] = option.Label
		}
		untitled := slices.DeleteFunc(slices.Clone(of.keys), func(key string) bool {
			_, ok := titles[titleKey{of.path, of.kind, key}]
			return ok
		})
		lost, err := deletedRecords(ctx, of.input, untitled)
		if err != nil {
			return err
		}
		for _, key := range lost {
			gone[titleKey{of.path, of.kind, key}] = true
		}
	}
	tenant := ""
	if key, ok := tenancy.Key[any](ctx); ok {
		tenant = fmt.Sprint(key)
	}
	for i, change := range changes {
		for _, of := range named[i] {
			for _, key := range of.keys {
				title, ok := titles[titleKey{of.path, of.kind, key}]
				if !ok && gone[titleKey{of.path, of.kind, key}] && change.entry.Tenant == tenant {
					title, ok = change.kept(of, key)
				}
				if !ok {
					continue
				}
				option := schema.SelectOption{Value: key, Label: title}
				if of.kind != "" {
					option.Parent = new(of.kind)
				}
				if change.OptionLabels == nil {
					change.OptionLabels = schema.OptionLabels{}
				}
				label := change.OptionLabels[of.path]
				label.Options = append(label.Options, option)
				change.OptionLabels[of.path] = label
			}
		}
	}

	return nil
}

// kept returns the title that the entry holds of the record of key.
func (c shownChange) kept(of *choice, key string) (string, bool) {
	for _, change := range c.entry.Changes {
		for _, title := range change.Labels[of.path] {
			if title.Value == key && (title.Parent == nil && of.kind == "" || title.Parent != nil && *title.Parent == of.kind) {
				return title.Label, true
			}
		}
	}

	return "", false
}

// beside returns the values that the entry holds beside the change's field, before and after the write, with the type of
// a polymorphic relationship that the write kept, which the entry's titles name.
func (c shownChange) beside(input bind.Input) (was, is schema.ResourceRecord) {
	was, is = schema.ResourceRecord{}, schema.ResourceRecord{}
	if input.Morph != nil {
		for _, change := range c.entry.Changes {
			for _, title := range change.Labels[c.Field] {
				if title.Parent != nil {
					kind := encodedOr(*title.Parent, nil)
					was[input.Morph.Kind.Column], is[input.Morph.Kind.Column] = kind, kind
				}
			}
		}
	}
	for _, change := range c.entry.Changes {
		if change.Label == "" {
			was[change.Field], is[change.Field] = change.Old, change.New
		}
	}
	path := strings.Split(c.Field, ".")
	for _, name := range path[:len(path)-1] {
		was, is = recordIn(was[name]), recordIn(is[name])
	}

	return was, is
}

func recordIn(raw jsontext.Value) schema.ResourceRecord {
	record := schema.ResourceRecord{}
	if len(raw) == 0 || json.Unmarshal(raw, &record) != nil || record == nil {
		return schema.ResourceRecord{}
	}

	return record
}

// deletedRecords returns those of keys, records that input chooses, whose record is gone, when the user on ctx may list
// the related resource. Of one that narrows its query, nobody can tell whether the user could see the record.
func deletedRecords(ctx context.Context, input bind.Input, keys []string) ([]string, error) {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok || len(keys) == 0 || input.Holds != nil {
		return nil, nil
	}
	related, ok := panel.resourceOf(input.Related)
	if !ok || related.isStored() || related.narrowed.IsSet() || related.nested != nil {
		return nil, nil
	}
	if allowed, err := isAllowed(related.authorizeViewAny(ctx)); err != nil || !allowed {
		return nil, err
	}
	of, err := keyFieldType(related.model.Type())
	parsed := bind.ParsedKeys(keys, of)
	if err != nil || len(parsed) == 0 {
		return nil, err
	}
	found, err := related.model.Query().WhereIn(related.resolved.keyColumn, parsed).Pluck(ctx, related.resolved.keyColumn)
	if err != nil {
		return nil, err
	}
	held := map[string]bool{}
	for _, key := range found {
		held[fmt.Sprint(key)] = true
	}

	var gone []string
	for _, key := range parsed {
		if text := fmt.Sprint(key); !held[text] {
			gone = append(gone, text)
		}
	}

	return gone, nil
}
