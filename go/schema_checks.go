package halogen

import (
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"slices"
	"strings"
	"sync"

	"halogenhq.dev/halogen/schema"
)

// declaredSchema is a schema that the panel draws, with what declares it.
type declaredSchema struct {
	owner string
	value any
}

// declaredSchemas returns the schemas that the panel declares at boot: the
// panel's own, each resource's that booted, each of their relation
// managers' that booted with them, each page's and each dashboard's.
func (p *Panel[U]) declaredSchemas(booted map[AnyResource]bool) []declaredSchema {
	declared := []declaredSchema{{fmt.Sprintf("the %s panel", p.id), p.shell.brand}}
	for _, group := range p.shell.groups {
		declared = append(declared, declaredSchema{fmt.Sprintf("the %s panel's %s navigation group", p.id, group.Label()), group.Schema()})
	}
	for i, resource := range p.resources {
		withSchema, ok := resource.(interface{ declaredSchema() any })
		if !booted[resource] || !ok {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i)
		owner := p.owner(resource.Labels().Slug+" resource", plugin)
		declared = append(declared, declaredSchema{owner, withSchema.declaredSchema()})
		managed, ok := resource.(interface{ relationManagers() []registeredManager })
		if !ok {
			continue
		}
		for _, entry := range managed.relationManagers() {
			related, ok := p.resourceOf(entry.manager.relatedModel())
			if !ok || !booted[related] {
				continue
			}
			if inner, ok := entry.manager.unbound(related).(interface{ declaredSchema() any }); ok {
				declared = append(declared, declaredSchema{owner + "'s " + entry.manager.name() + " relation manager", inner.declaredSchema()})
			}
		}
	}
	for _, page := range p.pages {
		if withSchema, ok := page.(interface{ declaredSchema() any }); ok {
			declared = append(declared, declaredSchema{p.owner(page.pageSlug()+" page", ""), withSchema.declaredSchema()})
		}
	}
	for _, dashboard := range p.dashboards {
		if withSchema, ok := dashboard.(interface{ declaredSchema() any }); ok {
			declared = append(declared, declaredSchema{p.owner(dashboardName(dashboard)+" dashboard", ""), withSchema.declaredSchema()})
		}
	}

	return declared
}

// dashboardName names dashboard in a problem: home for the panel's home,
// or else its path.
func dashboardName(dashboard interface {
	isHome() bool
	path() string
}) string {
	if dashboard.isHome() {
		return "home"
	}

	return strings.TrimPrefix(dashboard.path(), "/")
}

// declaredSchema returns the resource's schema as its builders declare it.
func (r *Resource[M, U]) declaredSchema() any {
	return r.declared
}

// declaredSchema returns the page's schema as its builders declare it.
func (pg *Page[D, U]) declaredSchema() any {
	return pg.declared
}

// declaredSchema returns the dashboard's filters' form, which it declares
// at boot.
func (d *Dashboard[U, F]) declaredSchema() any {
	return d.form.Schema
}

// schemaProblems returns the colors and icons that the panel's schemas name
// and that it can't draw: a color whose name isn't in kebab case or that
// its colors don't register, and an icon that is neither one of Lucide's
// that the contract lists nor a custom icon with a kebab-case name.
func (p *Panel[U]) schemaProblems(booted map[AnyResource]bool) []error {
	var registered []string
	if p.look.colors != nil {
		for _, name := range p.look.colors.names {
			if custom, ok := strings.CutPrefix(name, "custom-"); ok {
				registered = append(registered, custom)
			}
		}
	}
	lucide, err := lucideIcons()
	if err != nil {
		return []error{fmt.Errorf("halogen: the contract's icons: %w", err)}
	}
	var problems []error
	for _, declared := range p.declaredSchemas(booted) {
		encoded, err := json.Marshal(declared.value)
		if err != nil {
			continue
		}
		var decoded any
		if err := json.Unmarshal(encoded, &decoded); err != nil {
			continue
		}
		colors, icons := map[string]bool{}, map[string]bool{}
		walkLooks(decoded, colors, icons)
		for _, color := range slices.Sorted(mapsKeys(colors)) {
			name, custom := strings.CutPrefix(color, "custom:")
			switch {
			case !custom || slices.Contains(registered, name):
			case !IsKebab(name):
				problems = append(problems, fmt.Errorf("halogen: %s names the color %s, whose name isn't in kebab case: name it with schema.CustomColor, such as schema.CustomColor(\"teal\")", declared.owner, color))
			default:
				problems = append(problems, fmt.Errorf("halogen: %s names the color %s, which the panel doesn't register: add it to the panel's colors, as NewColors().Register(%q, \"#0d9488\")", declared.owner, name, name))
			}
		}
		for _, icon := range slices.Sorted(mapsKeys(icons)) {
			name, custom := strings.CutPrefix(icon, "custom:")
			switch {
			case custom && !IsKebab(name):
				problems = append(problems, fmt.Errorf("halogen: %s names the custom icon %q, whose name isn't in kebab case: name it with schema.CustomIcon, such as schema.CustomIcon(\"shop-mark\")", declared.owner, name))
			case !custom && !slices.Contains(lucide, icon):
				problems = append(problems, fmt.Errorf("halogen: %s names the icon %q, which isn't one of Lucide %s's: use a name that lucide.dev lists, or register a custom icon and name it with schema.CustomIcon", declared.owner, icon, schema.LucideVersion))
			}
		}
	}

	return problems
}

// mapsKeys returns the keys of set.
func mapsKeys(set map[string]bool) func(yield func(string) bool) {
	return func(yield func(string) bool) {
		for key := range set {
			if !yield(key) {
				return
			}
		}
	}
}

// iconKeys are the schema's properties that hold an icon, or a list or a
// map of icons.
var iconKeys = []string{
	"activeIcon", "completedIcon", "descriptionIcon", "emptyStateIcon", "falseIcon", "hintIcon", "icon",
	"icons", "modalIcon", "offIcon", "onIcon", "prefixIcon", "suffixIcon", "trueIcon",
}

// walkLooks adds to colors the colors that value, a decoded schema, names
// under a color property, color or one that ends in Color, or in a list or
// a map under colors, and to icons the icons that it names under an icon
// property.
func walkLooks(value any, colors, icons map[string]bool) {
	switch value := value.(type) {
	case map[string]any:
		for key, nested := range value {
			switch {
			case key == "color" || strings.HasSuffix(key, "Color"):
				if color, ok := nested.(string); ok {
					colors[color] = true
					continue
				}
			case key == "colors":
				strings_(nested, colors)
			case slices.Contains(iconKeys, key):
				if strings_(nested, icons) {
					continue
				}
			}
			walkLooks(nested, colors, icons)
		}
	case []any:
		for _, nested := range value {
			walkLooks(nested, colors, icons)
		}
	}
}

// strings_ adds to found the text of value, a text, or the texts of a list
// or a map of them, and reports whether value held only text.
func strings_(value any, found map[string]bool) bool {
	switch value := value.(type) {
	case string:
		found[value] = true
		return true
	case []any:
		for _, item := range value {
			if text, ok := item.(string); ok {
				found[text] = true
			}
		}
	case map[string]any:
		for _, item := range value {
			if text, ok := item.(string); ok {
				found[text] = true
			}
		}
	}

	return false
}

// lucideIcons returns the names of the Lucide icons that the contract lists,
// read once from its icons file, in order.
var lucideIcons = sync.OnceValues(func() ([]string, error) {
	file, err := fs.ReadFile(schema.Contract(), "icons.schema.json")
	if err != nil {
		return nil, err
	}
	var icons struct {
		Defs struct {
			LucideIcon struct {
				Enum []string `json:"enum"`
			} `json:"LucideIcon"`
		} `json:"$defs"`
	}
	if err := json.Unmarshal(file, &icons, json.RejectUnknownMembers(false)); err != nil {
		return nil, err
	}
	slices.Sort(icons.Defs.LucideIcon.Enum)

	return icons.Defs.LucideIcon.Enum, nil
})
