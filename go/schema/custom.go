package schema

import "encoding/json/jsontext"

// LucideVersion is the Lucide release whose icons the contract's
// LucideIcon lists, and that every renderer draws.
const LucideVersion = "1.89.0"

// IconNodes is the drawings of the icons that a response names, by icon, which it carries beside the
// names: each icon's SVG elements, a tag and its attributes each, in a view box of 24 by 24, as
// lucide-static's icon-nodes.json holds them. A Lucide icon's comes from that file, and a custom
// icon's from the icon set that draws it.
type IconNodes map[Icon]jsontext.Value

// CustomColor returns the color that the panel registers as name, in kebab
// case, as Colors.Register("teal", "#0d9488") does: "custom:teal". The panel
// refuses at boot a schema that names a color it doesn't register, or whose
// name isn't in kebab case.
func CustomColor(name string) Color {
	return Color("custom:" + name)
}

// CustomIcon returns the custom icon name, in kebab case: one that an icon
// set draws, whose name starts with the set's ID, as
// "custom:shop-icons-mark", or one that the host's asset module registers,
// as registerHalogenIcon("shop-mark", ...) does. The panel refuses at boot a
// schema that names an icon that isn't Lucide's, or a custom one whose name
// isn't in kebab case.
func CustomIcon(name string) Icon {
	return Icon("custom:" + name)
}

// CustomField is a form field that a component of the host's asset module
// renders, by the name it registers, with the field's props and the host's
// own.
type CustomField struct {
	FieldBase

	// Component is the name that the host's asset module registers the component under.
	Component string `json:"component"`
	// Custom is always "field".
	Custom string `json:"custom"`
	// Props is the host's own props, as the component's `<name>.schema.json` describes them.
	Props jsontext.Value `json:"props"`
	// Upload is the checks of the files that the field uploads through the panel's upload route, with the `upload`
	// that the renderer hands its component. Nil for a field that uploads none.
	Upload *CustomFieldUpload `json:"upload,omitzero"`
}

// CustomFieldUpload is what a host's field takes of each file that it
// uploads. The value names an upload by the token that the route answers,
// and the field's own code takes the file as the record saves.
type CustomFieldUpload struct {
	// AcceptedFileTypes is the MIME types, such as `application/pdf` or `image/*`, or the extensions, such as `pdf`,
	// that the file picker offers. The server checks each upload's content against them.
	AcceptedFileTypes []string `json:"acceptedFileTypes,omitzero"`
	// Image is whether the files are images.
	Image *bool `json:"image,omitzero"`
	// MaxSize is the largest file the field takes, in kilobytes of 1,024 bytes.
	MaxSize *int64 `json:"maxSize,omitzero"`
	// MinSize is the smallest file the field takes, in kilobytes of 1,024 bytes.
	MinSize *int64 `json:"minSize,omitzero"`
}

// CustomColumn is a table column whose cells a component of the host's
// asset module renders, as a custom field is a field.
type CustomColumn struct {
	ColumnBase

	// Component is the name that the host's asset module registers the component under.
	Component string `json:"component"`
	// Custom is always "column".
	Custom string `json:"custom"`
	// Description is the record's attribute whose value shows below each cell's, smaller and muted.
	Description *string `json:"description,omitzero"`
	// Lazy is whether the value is one that the server loads apart from the record, which the cell
	// shows a placeholder for until the page's LazyStates holds it, and then hands the component.
	Lazy *bool `json:"lazy,omitzero"`
	// Props is the host's own props, as the component's `<name>.schema.json` describes them.
	Props jsontext.Value `json:"props"`
	// Tooltip is the text shown on hover or focus of each cell.
	Tooltip *string `json:"tooltip,omitzero"`
}

// CustomFilter is a table filter whose control a component of the host's
// asset module renders, as a custom field is a field. The component writes
// the filter's value, an object of the fields of the filter's typed input,
// which the list's query string carries as filter[name][key]=value.
type CustomFilter struct {
	// AlwaysOn is whether the filter shows whatever the user chose.
	AlwaysOn *bool `json:"alwaysOn,omitzero"`
	// Component is the name that the host's asset module registers the component under.
	Component string `json:"component"`
	// Custom is always "filter".
	Custom string `json:"custom"`
	// Label is the filter's label, which names the component's control.
	Label string `json:"label"`
	// Name is the filter's key in filter[name].
	Name string `json:"name"`
	// Promoted is whether the list shows the filter as a button of its own beside its search.
	Promoted *bool `json:"promoted,omitzero"`
	// Props is the host's own props, as the component's `<name>.schema.json` describes them.
	Props jsontext.Value `json:"props"`
}

// CustomLayout is a layout that a component of the host's asset module
// renders around its children, each of which the panel draws in a slot that
// the component places, as a custom field is a field.
type CustomLayout struct {
	Visibility

	// Children are the fields, entries and layouts inside it, one slot each.
	Children []Component `json:"children"`
	// ColumnOrder is where the layout sits in its parent's grid's order.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the layout spans.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the layout starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Component is the name that the host's asset module registers the component under.
	Component string `json:"component"`
	// Custom is always "layout".
	Custom string `json:"custom"`
	// Props is the host's own props, as the component's `<name>.schema.json` describes them.
	Props jsontext.Value `json:"props"`
}
