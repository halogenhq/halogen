package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
)

// Component is a form's or an infolist's component, such as a field, an entry or a layout, as a form
// carries it: Component names the renderer, such as "TextInput", and every other key is a prop, such
// as "name", "label" or "hiddenOn". The model is open, so that a host's and a plugin's components fit
// it as a built-in does; [BuiltinComponent] holds a built-in's typed props, and [ComponentOf]
// converts one.
type Component struct {
	// Component is the name of the renderer, such as "TextInput".
	Component string `json:"component"`
	// Props is the component's props, by their camelCase names.
	Props map[string]jsontext.Value `json:",embed"`
}

// Column is a table column, as a table carries it: Component names the renderer, such as
// "TextColumn", and every other key is a prop. The model is open, as [Component] is; [BuiltinColumn]
// holds a built-in's typed props, and [ColumnOf] converts one.
type Column struct {
	// Component is the name of the renderer, such as "TextColumn".
	Component string `json:"component"`
	// Props is the column's props, by their camelCase names.
	Props map[string]jsontext.Value `json:",embed"`
}

// BuiltinComponent is a component that Halogen ships, with typed props, which the renderer tells
// apart by its "component". It holds one of its fields.
type BuiltinComponent struct {
	Checkbox  *Checkbox
	TextInput *TextInput
}

// ComponentOf converts a built-in into the open component that a form carries.
func ComponentOf(builtin BuiltinComponent) (Component, error) {
	var component Component
	data, err := json.Marshal(builtin)
	if err != nil {
		return component, err
	}

	return component, json.Unmarshal(data, &component)
}

// MarshalJSONTo writes the built-in's props with its "component".
func (b BuiltinComponent) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case b.Checkbox != nil:
		return json.MarshalEncode(enc, struct {
			Component string `json:"component"`
			*Checkbox
		}{"Checkbox", b.Checkbox})
	case b.TextInput != nil:
		return json.MarshalEncode(enc, struct {
			Component string `json:"component"`
			*TextInput
		}{"TextInput", b.TextInput})
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a built-in by its "component".
func (b *BuiltinComponent) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "component")
	if err != nil {
		return err
	}
	switch name {
	case "Checkbox":
		props := struct {
			Component string `json:"component"`
			*Checkbox
		}{Checkbox: new(Checkbox)}
		if err := json.Unmarshal(value, &props); err != nil {
			return err
		}
		*b = BuiltinComponent{Checkbox: props.Checkbox}
	case "TextInput":
		props := struct {
			Component string `json:"component"`
			*TextInput
		}{TextInput: new(TextInput)}
		if err := json.Unmarshal(value, &props); err != nil {
			return err
		}
		*b = BuiltinComponent{TextInput: props.TextInput}
	default:
		return fmt.Errorf("schema: %q is no built-in component that Go types", name)
	}

	return nil
}

// BuiltinColumn is a column that Halogen ships, with typed props, which the renderer tells apart by
// its "component". It holds one of its fields.
type BuiltinColumn struct {
	TextColumn *TextColumn
}

// ColumnOf converts a built-in into the open column that a table carries.
func ColumnOf(builtin BuiltinColumn) (Column, error) {
	var column Column
	data, err := json.Marshal(builtin)
	if err != nil {
		return column, err
	}

	return column, json.Unmarshal(data, &column)
}

// MarshalJSONTo writes the built-in's props with its "component".
func (b BuiltinColumn) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case b.TextColumn != nil:
		return json.MarshalEncode(enc, struct {
			Component string `json:"component"`
			*TextColumn
		}{"TextColumn", b.TextColumn})
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a built-in by its "component".
func (b *BuiltinColumn) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "component")
	if err != nil {
		return err
	}
	switch name {
	case "TextColumn":
		props := struct {
			Component string `json:"component"`
			*TextColumn
		}{TextColumn: new(TextColumn)}
		if err := json.Unmarshal(value, &props); err != nil {
			return err
		}
		*b = BuiltinColumn{TextColumn: props.TextColumn}
	default:
		return fmt.Errorf("schema: %q is no built-in column that Go types", name)
	}

	return nil
}

// ActionItem is an entry of a list of actions: an action, or a group of them, which has a "group".
// It holds one of its fields.
type ActionItem struct {
	Action *Action
	Group  *ActionGroup
}

// MarshalJSONTo writes the action or the group.
func (i ActionItem) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case i.Action != nil:
		return json.MarshalEncode(enc, i.Action)
	case i.Group != nil:
		return json.MarshalEncode(enc, i.Group)
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a group when the object has a "group", and an action otherwise.
func (i *ActionItem) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	value, err := dec.ReadValue()
	if err != nil {
		return err
	}
	var keys map[string]jsontext.Value
	if err := json.Unmarshal(value, &keys); err != nil {
		return err
	}
	if _, ok := keys["group"]; ok {
		group := new(ActionGroup)
		if err := json.Unmarshal(value, group); err != nil {
			return err
		}
		*i = ActionItem{Group: group}

		return nil
	}
	action := new(Action)
	if err := json.Unmarshal(value, action); err != nil {
		return err
	}
	*i = ActionItem{Action: action}

	return nil
}

// Records is a table's page of records: numbered with a total, numbered without one, or by cursor.
// It holds one of its fields.
type Records struct {
	Paginator *Paginator
	Simple    *SimplePaginator
	Cursor    *CursorPaginator
}

// IsZero reports whether the page holds no paginator, as a partial reload of a page's other props
// leaves it, so that omitzero leaves it out rather than fail to write it.
func (r Records) IsZero() bool {
	return r.Paginator == nil && r.Simple == nil && r.Cursor == nil
}

// MarshalJSONTo writes the paginator that the page holds.
func (r Records) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case r.Paginator != nil:
		return json.MarshalEncode(enc, r.Paginator)
	case r.Simple != nil:
		return json.MarshalEncode(enc, r.Simple)
	case r.Cursor != nil:
		return json.MarshalEncode(enc, r.Cursor)
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a cursor paginator when the object has a "next_cursor", a numbered one
// with its total when it has a "total", and a simple one otherwise.
func (r *Records) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	value, err := dec.ReadValue()
	if err != nil {
		return err
	}
	var keys map[string]jsontext.Value
	if err := json.Unmarshal(value, &keys); err != nil {
		return err
	}
	_, cursor := keys["next_cursor"]
	_, total := keys["total"]
	switch {
	case cursor:
		*r = Records{Cursor: new(CursorPaginator)}
		return json.Unmarshal(value, r.Cursor)
	case total:
		*r = Records{Paginator: new(Paginator)}
		return json.Unmarshal(value, r.Paginator)
	default:
		*r = Records{Simple: new(SimplePaginator)}
		return json.Unmarshal(value, r.Simple)
	}
}

// readTagged reads an object, and the string at its key tag.
func readTagged(dec *jsontext.Decoder, tag string) (string, jsontext.Value, error) {
	value, err := dec.ReadValue()
	if err != nil {
		return "", nil, err
	}
	var keys map[string]jsontext.Value
	if err := json.Unmarshal(value, &keys); err != nil {
		return "", nil, err
	}
	var name string
	if raw, ok := keys[tag]; ok {
		if err := json.Unmarshal(raw, &name); err != nil {
			return "", nil, fmt.Errorf("schema: the %q of %s isn't a string: %w", tag, value, err)
		}
	}

	return name, value, nil
}
