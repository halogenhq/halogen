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

// BuiltinComponent is a component that Halogen ships, a field, a layout or an entry, with typed
// props, which the renderer tells apart by its "component". It holds one of its fields.
type BuiltinComponent struct {
	Checkbox         *Checkbox
	CheckboxList     *CheckboxList
	CodeEditor       *CodeEditor
	ColorPicker      *ColorPicker
	DateRangePicker  *DateRangePicker
	DateTimePicker   *DateTimePicker
	FileUpload       *FileUpload
	Hidden           *Hidden
	IconPicker       *IconPicker
	PhoneInput       *PhoneInput
	KeyValue         *KeyValue
	OneTimeCodeInput *OneTimeCodeInput
	Radio            *Radio
	Select           *Select
	Slider           *Slider
	TagsInput        *TagsInput
	Textarea         *Textarea
	TextInput        *TextInput
	TimePicker       *TimePicker
	Toggle           *Toggle
	ToggleButtons    *ToggleButtons
	TreeSelect       *TreeSelect

	Builder        *Builder
	MarkdownEditor *MarkdownEditor
	Repeater       *Repeater
	RichEditor     *RichEditor

	AIAccess      *AIAccess
	Callout       *Callout
	EmptyState    *EmptyState
	Fieldset      *Fieldset
	Flex          *Flex
	FusedGroup    *FusedGroup
	Grid          *Grid
	Group         *Group
	Icon          *IconPrime
	Image         *ImagePrime
	Section       *Section
	Step          *Step
	Tab           *Tab
	Tabs          *Tabs
	Text          *TextPrime
	UnorderedList *UnorderedList
	Wizard        *Wizard

	CodeEntry       *CodeEntry
	ColorEntry      *ColorEntry
	FileEntry       *FileEntry
	IconEntry       *IconEntry
	ImageEntry      *ImageEntry
	KeyValueEntry   *KeyValueEntry
	ProgressEntry   *ProgressEntry
	RepeatableEntry *RepeatableEntry
	SparklineEntry  *SparklineEntry
	TextEntry       *TextEntry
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
		return encodeTagged(enc, "Checkbox", b.Checkbox)
	case b.CheckboxList != nil:
		return encodeTagged(enc, "CheckboxList", b.CheckboxList)
	case b.CodeEditor != nil:
		return encodeTagged(enc, "CodeEditor", b.CodeEditor)
	case b.ColorPicker != nil:
		return encodeTagged(enc, "ColorPicker", b.ColorPicker)
	case b.IconPicker != nil:
		return encodeTagged(enc, "IconPicker", b.IconPicker)
	case b.PhoneInput != nil:
		return encodeTagged(enc, "PhoneInput", b.PhoneInput)
	case b.DateRangePicker != nil:
		return encodeTagged(enc, "DateRangePicker", b.DateRangePicker)
	case b.DateTimePicker != nil:
		return encodeTagged(enc, "DateTimePicker", b.DateTimePicker)
	case b.FileUpload != nil:
		return encodeTagged(enc, "FileUpload", b.FileUpload)
	case b.Hidden != nil:
		return encodeTagged(enc, "Hidden", b.Hidden)
	case b.KeyValue != nil:
		return encodeTagged(enc, "KeyValue", b.KeyValue)
	case b.OneTimeCodeInput != nil:
		return encodeTagged(enc, "OneTimeCodeInput", b.OneTimeCodeInput)
	case b.Radio != nil:
		return encodeTagged(enc, "Radio", b.Radio)
	case b.Select != nil:
		return encodeTagged(enc, "Select", b.Select)
	case b.Slider != nil:
		return encodeTagged(enc, "Slider", b.Slider)
	case b.TagsInput != nil:
		return encodeTagged(enc, "TagsInput", b.TagsInput)
	case b.Textarea != nil:
		return encodeTagged(enc, "Textarea", b.Textarea)
	case b.TextInput != nil:
		return encodeTagged(enc, "TextInput", b.TextInput)
	case b.TimePicker != nil:
		return encodeTagged(enc, "TimePicker", b.TimePicker)
	case b.Toggle != nil:
		return encodeTagged(enc, "Toggle", b.Toggle)
	case b.ToggleButtons != nil:
		return encodeTagged(enc, "ToggleButtons", b.ToggleButtons)
	case b.TreeSelect != nil:
		return encodeTagged(enc, "TreeSelect", b.TreeSelect)
	case b.Builder != nil:
		return encodeTagged(enc, "Builder", b.Builder)
	case b.MarkdownEditor != nil:
		return encodeTagged(enc, "MarkdownEditor", b.MarkdownEditor)
	case b.Repeater != nil:
		return encodeTagged(enc, "Repeater", b.Repeater)
	case b.RichEditor != nil:
		return encodeTagged(enc, "RichEditor", b.RichEditor)
	case b.AIAccess != nil:
		return encodeTagged(enc, "AiAccess", b.AIAccess)
	case b.Callout != nil:
		return encodeTagged(enc, "Callout", b.Callout)
	case b.EmptyState != nil:
		return encodeTagged(enc, "EmptyState", b.EmptyState)
	case b.Fieldset != nil:
		return encodeTagged(enc, "Fieldset", b.Fieldset)
	case b.Flex != nil:
		return encodeTagged(enc, "Flex", b.Flex)
	case b.FusedGroup != nil:
		return encodeTagged(enc, "FusedGroup", b.FusedGroup)
	case b.Grid != nil:
		return encodeTagged(enc, "Grid", b.Grid)
	case b.Group != nil:
		return encodeTagged(enc, "Group", b.Group)
	case b.Icon != nil:
		return encodeTagged(enc, "Icon", b.Icon)
	case b.Image != nil:
		return encodeTagged(enc, "Image", b.Image)
	case b.Section != nil:
		return encodeTagged(enc, "Section", b.Section)
	case b.Step != nil:
		return encodeTagged(enc, "Step", b.Step)
	case b.Tab != nil:
		return encodeTagged(enc, "Tab", b.Tab)
	case b.Tabs != nil:
		return encodeTagged(enc, "Tabs", b.Tabs)
	case b.Text != nil:
		return encodeTagged(enc, "Text", b.Text)
	case b.UnorderedList != nil:
		return encodeTagged(enc, "UnorderedList", b.UnorderedList)
	case b.Wizard != nil:
		return encodeTagged(enc, "Wizard", b.Wizard)
	case b.CodeEntry != nil:
		return encodeTagged(enc, "CodeEntry", b.CodeEntry)
	case b.ColorEntry != nil:
		return encodeTagged(enc, "ColorEntry", b.ColorEntry)
	case b.FileEntry != nil:
		return encodeTagged(enc, "FileEntry", b.FileEntry)
	case b.IconEntry != nil:
		return encodeTagged(enc, "IconEntry", b.IconEntry)
	case b.ImageEntry != nil:
		return encodeTagged(enc, "ImageEntry", b.ImageEntry)
	case b.KeyValueEntry != nil:
		return encodeTagged(enc, "KeyValueEntry", b.KeyValueEntry)
	case b.ProgressEntry != nil:
		return encodeTagged(enc, "ProgressEntry", b.ProgressEntry)
	case b.RepeatableEntry != nil:
		return encodeTagged(enc, "RepeatableEntry", b.RepeatableEntry)
	case b.SparklineEntry != nil:
		return encodeTagged(enc, "SparklineEntry", b.SparklineEntry)
	case b.TextEntry != nil:
		return encodeTagged(enc, "TextEntry", b.TextEntry)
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
		*b = BuiltinComponent{Checkbox: new(Checkbox)}
		return decodeTagged(value, b.Checkbox)
	case "CheckboxList":
		*b = BuiltinComponent{CheckboxList: new(CheckboxList)}
		return decodeTagged(value, b.CheckboxList)
	case "CodeEditor":
		*b = BuiltinComponent{CodeEditor: new(CodeEditor)}
		return decodeTagged(value, b.CodeEditor)
	case "ColorPicker":
		*b = BuiltinComponent{ColorPicker: new(ColorPicker)}
		return decodeTagged(value, b.ColorPicker)
	case "IconPicker":
		*b = BuiltinComponent{IconPicker: new(IconPicker)}
		return decodeTagged(value, b.IconPicker)
	case "PhoneInput":
		*b = BuiltinComponent{PhoneInput: new(PhoneInput)}
		return decodeTagged(value, b.PhoneInput)
	case "DateRangePicker":
		*b = BuiltinComponent{DateRangePicker: new(DateRangePicker)}
		return decodeTagged(value, b.DateRangePicker)
	case "DateTimePicker":
		*b = BuiltinComponent{DateTimePicker: new(DateTimePicker)}
		return decodeTagged(value, b.DateTimePicker)
	case "FileUpload":
		*b = BuiltinComponent{FileUpload: new(FileUpload)}
		return decodeTagged(value, b.FileUpload)
	case "Hidden":
		*b = BuiltinComponent{Hidden: new(Hidden)}
		return decodeTagged(value, b.Hidden)
	case "KeyValue":
		*b = BuiltinComponent{KeyValue: new(KeyValue)}
		return decodeTagged(value, b.KeyValue)
	case "OneTimeCodeInput":
		*b = BuiltinComponent{OneTimeCodeInput: new(OneTimeCodeInput)}
		return decodeTagged(value, b.OneTimeCodeInput)
	case "Radio":
		*b = BuiltinComponent{Radio: new(Radio)}
		return decodeTagged(value, b.Radio)
	case "Select":
		*b = BuiltinComponent{Select: new(Select)}
		return decodeTagged(value, b.Select)
	case "Slider":
		*b = BuiltinComponent{Slider: new(Slider)}
		return decodeTagged(value, b.Slider)
	case "TagsInput":
		*b = BuiltinComponent{TagsInput: new(TagsInput)}
		return decodeTagged(value, b.TagsInput)
	case "Textarea":
		*b = BuiltinComponent{Textarea: new(Textarea)}
		return decodeTagged(value, b.Textarea)
	case "TextInput":
		*b = BuiltinComponent{TextInput: new(TextInput)}
		return decodeTagged(value, b.TextInput)
	case "TimePicker":
		*b = BuiltinComponent{TimePicker: new(TimePicker)}
		return decodeTagged(value, b.TimePicker)
	case "Toggle":
		*b = BuiltinComponent{Toggle: new(Toggle)}
		return decodeTagged(value, b.Toggle)
	case "ToggleButtons":
		*b = BuiltinComponent{ToggleButtons: new(ToggleButtons)}
		return decodeTagged(value, b.ToggleButtons)
	case "TreeSelect":
		*b = BuiltinComponent{TreeSelect: new(TreeSelect)}
		return decodeTagged(value, b.TreeSelect)
	case "Builder":
		*b = BuiltinComponent{Builder: new(Builder)}
		return decodeTagged(value, b.Builder)
	case "MarkdownEditor":
		*b = BuiltinComponent{MarkdownEditor: new(MarkdownEditor)}
		return decodeTagged(value, b.MarkdownEditor)
	case "Repeater":
		*b = BuiltinComponent{Repeater: new(Repeater)}
		return decodeTagged(value, b.Repeater)
	case "RichEditor":
		*b = BuiltinComponent{RichEditor: new(RichEditor)}
		return decodeTagged(value, b.RichEditor)
	case "AiAccess":
		*b = BuiltinComponent{AIAccess: new(AIAccess)}
		return decodeTagged(value, b.AIAccess)
	case "Callout":
		*b = BuiltinComponent{Callout: new(Callout)}
		return decodeTagged(value, b.Callout)
	case "EmptyState":
		*b = BuiltinComponent{EmptyState: new(EmptyState)}
		return decodeTagged(value, b.EmptyState)
	case "Fieldset":
		*b = BuiltinComponent{Fieldset: new(Fieldset)}
		return decodeTagged(value, b.Fieldset)
	case "Flex":
		*b = BuiltinComponent{Flex: new(Flex)}
		return decodeTagged(value, b.Flex)
	case "FusedGroup":
		*b = BuiltinComponent{FusedGroup: new(FusedGroup)}
		return decodeTagged(value, b.FusedGroup)
	case "Grid":
		*b = BuiltinComponent{Grid: new(Grid)}
		return decodeTagged(value, b.Grid)
	case "Group":
		*b = BuiltinComponent{Group: new(Group)}
		return decodeTagged(value, b.Group)
	case "Icon":
		*b = BuiltinComponent{Icon: new(IconPrime)}
		return decodeTagged(value, b.Icon)
	case "Image":
		*b = BuiltinComponent{Image: new(ImagePrime)}
		return decodeTagged(value, b.Image)
	case "Section":
		*b = BuiltinComponent{Section: new(Section)}
		return decodeTagged(value, b.Section)
	case "Step":
		*b = BuiltinComponent{Step: new(Step)}
		return decodeTagged(value, b.Step)
	case "Tab":
		*b = BuiltinComponent{Tab: new(Tab)}
		return decodeTagged(value, b.Tab)
	case "Tabs":
		*b = BuiltinComponent{Tabs: new(Tabs)}
		return decodeTagged(value, b.Tabs)
	case "Text":
		*b = BuiltinComponent{Text: new(TextPrime)}
		return decodeTagged(value, b.Text)
	case "UnorderedList":
		*b = BuiltinComponent{UnorderedList: new(UnorderedList)}
		return decodeTagged(value, b.UnorderedList)
	case "Wizard":
		*b = BuiltinComponent{Wizard: new(Wizard)}
		return decodeTagged(value, b.Wizard)
	case "CodeEntry":
		*b = BuiltinComponent{CodeEntry: new(CodeEntry)}
		return decodeTagged(value, b.CodeEntry)
	case "ColorEntry":
		*b = BuiltinComponent{ColorEntry: new(ColorEntry)}
		return decodeTagged(value, b.ColorEntry)
	case "FileEntry":
		*b = BuiltinComponent{FileEntry: new(FileEntry)}
		return decodeTagged(value, b.FileEntry)
	case "IconEntry":
		*b = BuiltinComponent{IconEntry: new(IconEntry)}
		return decodeTagged(value, b.IconEntry)
	case "ImageEntry":
		*b = BuiltinComponent{ImageEntry: new(ImageEntry)}
		return decodeTagged(value, b.ImageEntry)
	case "KeyValueEntry":
		*b = BuiltinComponent{KeyValueEntry: new(KeyValueEntry)}
		return decodeTagged(value, b.KeyValueEntry)
	case "ProgressEntry":
		*b = BuiltinComponent{ProgressEntry: new(ProgressEntry)}
		return decodeTagged(value, b.ProgressEntry)
	case "RepeatableEntry":
		*b = BuiltinComponent{RepeatableEntry: new(RepeatableEntry)}
		return decodeTagged(value, b.RepeatableEntry)
	case "SparklineEntry":
		*b = BuiltinComponent{SparklineEntry: new(SparklineEntry)}
		return decodeTagged(value, b.SparklineEntry)
	case "TextEntry":
		*b = BuiltinComponent{TextEntry: new(TextEntry)}
		return decodeTagged(value, b.TextEntry)
	default:
		return fmt.Errorf("schema: %q is no built-in component that Go types", name)
	}
}

// BuiltinColumn is a column that Halogen ships, with typed props, which the renderer tells apart by
// its "component". It holds one of its fields.
type BuiltinColumn struct {
	CheckboxColumn  *CheckboxColumn
	ColorColumn     *ColorColumn
	IconColumn      *IconColumn
	ImageColumn     *ImageColumn
	ProgressColumn  *ProgressColumn
	SelectColumn    *SelectColumn
	SparklineColumn *SparklineColumn
	TextColumn      *TextColumn
	TextInputColumn *TextInputColumn
	ToggleColumn    *ToggleColumn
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
	case b.CheckboxColumn != nil:
		return encodeTagged(enc, "CheckboxColumn", b.CheckboxColumn)
	case b.ColorColumn != nil:
		return encodeTagged(enc, "ColorColumn", b.ColorColumn)
	case b.IconColumn != nil:
		return encodeTagged(enc, "IconColumn", b.IconColumn)
	case b.ImageColumn != nil:
		return encodeTagged(enc, "ImageColumn", b.ImageColumn)
	case b.ProgressColumn != nil:
		return encodeTagged(enc, "ProgressColumn", b.ProgressColumn)
	case b.SelectColumn != nil:
		return encodeTagged(enc, "SelectColumn", b.SelectColumn)
	case b.SparklineColumn != nil:
		return encodeTagged(enc, "SparklineColumn", b.SparklineColumn)
	case b.TextColumn != nil:
		return encodeTagged(enc, "TextColumn", b.TextColumn)
	case b.TextInputColumn != nil:
		return encodeTagged(enc, "TextInputColumn", b.TextInputColumn)
	case b.ToggleColumn != nil:
		return encodeTagged(enc, "ToggleColumn", b.ToggleColumn)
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
	case "CheckboxColumn":
		*b = BuiltinColumn{CheckboxColumn: new(CheckboxColumn)}
		return decodeTagged(value, b.CheckboxColumn)
	case "ColorColumn":
		*b = BuiltinColumn{ColorColumn: new(ColorColumn)}
		return decodeTagged(value, b.ColorColumn)
	case "IconColumn":
		*b = BuiltinColumn{IconColumn: new(IconColumn)}
		return decodeTagged(value, b.IconColumn)
	case "ImageColumn":
		*b = BuiltinColumn{ImageColumn: new(ImageColumn)}
		return decodeTagged(value, b.ImageColumn)
	case "ProgressColumn":
		*b = BuiltinColumn{ProgressColumn: new(ProgressColumn)}
		return decodeTagged(value, b.ProgressColumn)
	case "SelectColumn":
		*b = BuiltinColumn{SelectColumn: new(SelectColumn)}
		return decodeTagged(value, b.SelectColumn)
	case "SparklineColumn":
		*b = BuiltinColumn{SparklineColumn: new(SparklineColumn)}
		return decodeTagged(value, b.SparklineColumn)
	case "TextColumn":
		*b = BuiltinColumn{TextColumn: new(TextColumn)}
		return decodeTagged(value, b.TextColumn)
	case "TextInputColumn":
		*b = BuiltinColumn{TextInputColumn: new(TextInputColumn)}
		return decodeTagged(value, b.TextInputColumn)
	case "ToggleColumn":
		*b = BuiltinColumn{ToggleColumn: new(ToggleColumn)}
		return decodeTagged(value, b.ToggleColumn)
	default:
		return fmt.Errorf("schema: %q is no built-in column that Go types", name)
	}
}

func encodeTagged(enc *jsontext.Encoder, name string, props any) error {
	return encodeWithTag(enc, "component", name, props)
}

func encodeWithTag(enc *jsontext.Encoder, tagged, name string, props any) error {
	data, err := json.Marshal(props)
	if err != nil {
		return err
	}
	tag, err := json.Marshal(name)
	if err != nil {
		return err
	}
	object := append([]byte(`{"`+tagged+`":`), tag...)
	if len(data) > 2 {
		object = append(append(object, ','), data[1:]...)
	} else {
		object = append(object, '}')
	}

	return enc.WriteValue(object)
}

// encodeTyped is encodeTagged for a union that its "type" tells apart.
func encodeTyped(enc *jsontext.Encoder, name string, props any) error {
	return encodeWithTag(enc, "type", name, props)
}

func decodeTagged(value jsontext.Value, props any) error {
	return json.Unmarshal(value, props)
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
