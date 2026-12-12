package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"

	"halogenhq.dev/halogen/schema"
)

// Access is what one user may do with a form's fields, by their VisibleFor
// and EditableFor: the columns of the fields hidden from them, which the
// pages leave out with their values, and of those that they see read-only.
// The server neither validates nor writes either.
type Access struct {
	hidden   map[string]bool
	readOnly map[string]bool
}

// ResolveAccess asks the abilities of inputs about the user on ctx.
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
	}

	return access, nil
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
// record of an edit page.
func (a Access) Hide(record schema.ResourceRecord) {
	for column := range a.hidden {
		delete(record, column)
	}
}

// Form returns form as the user sees it: without the hidden fields, and
// with the read-only ones marked so.
func (a Access) Form(form schema.Form) schema.Form {
	if len(a.hidden) == 0 && len(a.readOnly) == 0 {
		return form
	}
	form.Components = eachField(form.Components, func(column string, component *schema.Component) bool {
		if a.hidden[column] {
			return false
		}
		if a.readOnly[column] {
			setProp(component, "readOnly", jsontext.Value("true"))
		}
		return true
	})

	return form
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
