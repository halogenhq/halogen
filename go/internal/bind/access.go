package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Access is what one user may do with a form's fields, by their VisibleFor
// and EditableFor: the columns of the fields hidden from them, which the
// pages leave out with their values, and of those that they see read-only,
// and the same of the fields of each list's items. The server neither
// validates nor writes either.
type Access struct {
	hidden   map[string]bool
	readOnly map[string]bool
	// items is what the user may do with the fields of a list's items, by
	// the list's column, or for a builder's blocks of one type, the column
	// and the type, as sections.sponsor, for each list whose items hide or
	// lock a field from them. Such a list is read-only for them, as its
	// EditableFor says, since a JSON list is written whole.
	items map[string]Access
}

// ResolveAccess asks the abilities of inputs, and of their lists' items'
// fields, about the user on ctx.
func ResolveAccess(ctx context.Context, inputs []Input) (Access, error) {
	access := Access{hidden: map[string]bool{}, readOnly: map[string]bool{}}
	for _, input := range inputs {
		column := input.Field.Column
		if input.VisibleFor != nil {
			visible, err := input.VisibleFor(ctx)
			if err != nil {
				return Access{}, err
			}
			if !visible {
				access.hidden[column] = true
				continue
			}
		}
		if input.EditableFor != nil {
			editable, err := input.EditableFor(ctx)
			if err != nil {
				return Access{}, err
			}
			if !editable {
				access.readOnly[column] = true
			}
		}
		if input.Items == nil {
			continue
		}
		for _, kind := range input.Items.Kinds {
			items, err := ResolveAccess(ctx, kind.Inputs)
			if err != nil {
				return Access{}, err
			}
			if !items.isRestricted() {
				continue
			}
			if access.items == nil {
				access.items = map[string]Access{}
			}
			access.items[itemsKey(column, kind.Block)] = items
		}
	}

	return access, nil
}

// itemsKey returns the key of the access to the items of the list column,
// or of its blocks of the type block.
func itemsKey(column, block string) string {
	if block == "" {
		return column
	}

	return column + "." + block
}

// isRestricted reports whether the access hides or locks a field, or one of
// a list's items' fields.
func (a Access) isRestricted() bool {
	return len(a.hidden) > 0 || len(a.readOnly) > 0 || len(a.items) > 0
}

// IsHidden reports whether the pages leave out the field of column.
func (a Access) IsHidden(column string) bool {
	return a.hidden[column]
}

// IsLocked reports whether the user may not write the field of column: it
// is hidden from them, or read-only.
func (a Access) IsLocked(column string) bool {
	return a.hidden[column] || a.readOnly[column]
}

// Hide removes the values of the hidden fields from record, such as the
// record of an edit page, and those of the hidden fields of each list's
// items from its items.
func (a Access) Hide(record schema.ResourceRecord) {
	for column := range a.hidden {
		delete(record, column)
	}
	for key, items := range a.items {
		column, block, _ := strings.Cut(key, ".")
		var list []map[string]jsontext.Value
		if json.Unmarshal(record[column], &list) != nil {
			continue
		}
		for _, item := range list {
			if block == "" {
				items.Hide(item)
				continue
			}
			var kind string
			var data schema.ResourceRecord
			if json.Unmarshal(item["type"], &kind) != nil || kind != block || json.Unmarshal(item["data"], &data) != nil {
				continue
			}
			items.Hide(data)
			if encoded, err := json.Marshal(data, json.Deterministic(true)); err == nil {
				item["data"] = encoded
			}
		}
		if encoded, err := json.Marshal(list, json.Deterministic(true)); err == nil {
			record[column] = encoded
		}
	}
}

// Form returns form as the user sees it: without the hidden fields, with
// the read-only ones marked so, and each list's items' fields likewise.
func (a Access) Form(form schema.Form) schema.Form {
	if !a.isRestricted() {
		return form
	}
	form.Components = eachField(form.Components, func(column string, component *schema.Component) bool {
		if a.hidden[column] {
			return false
		}
		if a.readOnly[column] {
			setProp(component, "readOnly", jsontext.Value("true"))
		}
		a.itemsForm(column, component)
		return true
	})

	return form
}

// itemsForm gives component, the field of column, the items' forms as the
// user sees them: a repeater's children, or the children of each of a
// builder's blocks.
func (a Access) itemsForm(column string, component *schema.Component) {
	shown := func(encoded jsontext.Value, items Access) (jsontext.Value, bool) {
		var children []schema.Component
		if json.Unmarshal(encoded, &children) != nil {
			return nil, false
		}
		kept, err := json.Marshal(items.Form(schema.Form{Components: children}).Components)
		return kept, err == nil
	}
	if items, ok := a.items[column]; ok {
		if kept, ok := shown(component.Props["children"], items); ok {
			setProp(component, "children", kept)
		}
	}
	var blocks []map[string]jsontext.Value
	if len(a.items) == 0 || json.Unmarshal(component.Props["blocks"], &blocks) != nil {
		return
	}
	changed := false
	for _, block := range blocks {
		var name string
		_ = json.Unmarshal(block["name"], &name)
		items, ok := a.items[itemsKey(column, name)]
		if !ok {
			continue
		}
		if kept, ok := shown(block["children"], items); ok {
			block["children"], changed = kept, true
		}
	}
	if encoded, err := json.Marshal(blocks, json.Deterministic(true)); changed && err == nil {
		setProp(component, "blocks", encoded)
	}
}

// GrantOptionForms returns form with the option forms that grants give the
// relationship selects, by column, marked on their props.
func GrantOptionForms(form schema.Form, grants map[string]OptionForms) schema.Form {
	form.Components = eachField(form.Components, func(column string, component *schema.Component) bool {
		grant := grants[column]
		if grant.Create {
			setProp(component, "createOptionForm", jsontext.Value("true"))
		}
		if grant.Edit {
			setProp(component, "editOptionForm", jsontext.Value("true"))
		}
		return true
	})

	return form
}

// Defaults returns form with the defaults of the inputs that compute theirs
// for the request on ctx.
func Defaults(ctx context.Context, inputs []Input, form schema.Form) (schema.Form, error) {
	defaults := map[string]jsontext.Value{}
	for _, input := range inputs {
		if input.DefaultFunc == nil {
			continue
		}
		value, err := input.DefaultFunc(ctx)
		if err != nil {
			return schema.Form{}, err
		}
		defaults[input.Field.Column] = value
	}

	return Fill(form, defaults), nil
}

// Fill returns form with values, by column, as the defaults of its fields,
// which the create page starts with.
func Fill(form schema.Form, values map[string]jsontext.Value) schema.Form {
	if len(values) == 0 {
		return form
	}
	form.Components = eachField(form.Components, func(column string, component *schema.Component) bool {
		if value, ok := values[column]; ok {
			setProp(component, "default", value)
		}
		return true
	})

	return form
}

// eachField returns components with change applied to each field of the
// form, by its column, and without those that change drops. A field's own
// children, such as a repeater's, are named within it, so only those of a
// component that names no column, a layout, are fields of the form.
func eachField(components []schema.Component, change func(column string, component *schema.Component) bool) []schema.Component {
	var changed []schema.Component
	for _, component := range components {
		if column := nameOf(component); column != "" {
			if !change(column, &component) {
				continue
			}
		} else {
			var children []schema.Component
			if value, ok := component.Props["children"]; ok && json.Unmarshal(value, &children) == nil {
				if kept, err := json.Marshal(eachField(children, change)); err == nil {
					setProp(&component, "children", kept)
				}
			}
		}
		changed = append(changed, component)
	}

	return changed
}

// setProp sets a prop of component, on a copy of its props.
func setProp(component *schema.Component, name string, value jsontext.Value) {
	component.Props = maps.Clone(component.Props)
	component.Props[name] = value
}

// nameOf returns the column that a field's component writes, its name prop,
// or "" for a component that writes none.
func nameOf(component schema.Component) string {
	var name string
	if value, ok := component.Props["name"]; ok && json.Unmarshal(value, &name) == nil {
		return name
	}

	return ""
}
