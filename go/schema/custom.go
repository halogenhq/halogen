package schema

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
