package schema

import "encoding/json/jsontext"

// LucideVersion is the Lucide release whose icons the contract's
// LucideIcon lists, and that every renderer draws.
const LucideVersion = "1.85.0"

// CustomColor returns the color that the panel registers as name, in kebab
// case, as Colors.Register("teal", "#0d9488") does: "custom:teal". The panel
// refuses at boot a schema that names a color it doesn't register, or whose
// name isn't in kebab case.
func CustomColor(name string) Color {
	return Color("custom:" + name)
}

// CustomIcon returns the icon that the host's asset module registers as
// name, in kebab case, as registerHalogenIcon("shop-mark", ...) does:
// "custom:shop-mark". The panel refuses at boot a schema that names an icon
// that isn't Lucide's, or a custom one whose name isn't in kebab case.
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
}

// CustomColumn is a table column whose cells a component of the host's
// asset module renders, as a custom field is a field.
type CustomColumn struct {
	ColumnBase

	// Component is the name that the host's asset module registers the component under.
	Component string `json:"component"`
	// Custom is always "column".
	Custom string `json:"custom"`
	// Props is the host's own props, as the component's `<name>.schema.json` describes them.
	Props jsontext.Value `json:"props"`
}
