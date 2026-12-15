package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"maps"
	"reflect"
	"slices"
	"strings"
	"sync"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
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
		declared = append(declared, declaredSchema{fmt.Sprintf("the %s panel's %s navigation group", p.id, group.Label()), group.Schema(context.Background())})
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
			declared = append(declared, declaredSchema{p.owner(dashboardName(dashboard), ""), withSchema.declaredSchema()})
		}
	}

	return declared
}

// dashboardName names dashboard in a problem: the home dashboard, or the
// dashboard at its path.
func dashboardName(dashboard interface {
	isHome() bool
	path() string
}) string {
	if dashboard.isHome() {
		return "home dashboard"
	}

	return fmt.Sprintf("dashboard at %q", dashboard.path())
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
	iconProps, err := iconProperties()
	if err != nil {
		return []error{fmt.Errorf("halogen: the contract's icon properties: %w", err)}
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
		walkLooks(decoded, iconProps, colors, icons)
		for _, color := range slices.Sorted(maps.Keys(colors)) {
			name, custom := strings.CutPrefix(color, "custom:")
			switch {
			case !custom || slices.Contains(registered, name):
			case !names.IsKebab(name):
				problems = append(problems, fmt.Errorf("halogen: %s names the color %s, whose name isn't in kebab case: name it with schema.CustomColor, such as schema.CustomColor(\"teal\")", declared.owner, color))
			default:
				problems = append(problems, fmt.Errorf("halogen: %s names the color %s, which the panel doesn't register: add it to the panel's colors, as NewColors().Register(%q, \"#0d9488\")", declared.owner, name, name))
			}
		}
		for _, icon := range slices.Sorted(maps.Keys(icons)) {
			name, custom := strings.CutPrefix(icon, "custom:")
			switch {
			case custom && !names.IsKebab(name):
				problems = append(problems, fmt.Errorf("halogen: %s names the custom icon %q, whose name isn't in kebab case: name it with schema.CustomIcon, such as schema.CustomIcon(\"shop-mark\")", declared.owner, name))
			case !custom && !slices.Contains(lucide, icon):
				problems = append(problems, fmt.Errorf("halogen: %s names the icon %q, which isn't one of Lucide %s's: use a name that lucide.dev lists, or register a custom icon and name it with schema.CustomIcon", declared.owner, icon, schema.LucideVersion))
			}
		}
	}

	return problems
}

// walkLooks adds to colors the colors that value, a decoded schema, names
// under a color property, color or one that ends in Color, or in a list or
// a map under colors, and to icons the icons that it names under one of
// iconProps.
func walkLooks(value any, iconProps, colors, icons map[string]bool) {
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
				addTexts(nested, colors)
			case iconProps[key]:
				if addTexts(nested, icons) {
					continue
				}
			}
			walkLooks(nested, iconProps, colors, icons)
		}
	case []any:
		for _, nested := range value {
			walkLooks(nested, iconProps, colors, icons)
		}
	}
}

// addTexts adds to found the text of value, a text, or the texts of a list
// or a map of them, and reports whether value held only text.
func addTexts(value any, found map[string]bool) bool {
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

// iconProperties returns the properties of the contract's schemas that hold
// an icon, or a list or a map of icons, read once from its files: those
// whose schema refers to the Icon of icons.schema.json.
var iconProperties = sync.OnceValues(func() (map[string]bool, error) {
	files, err := fs.Glob(schema.Contract(), "*.schema.json")
	if err != nil {
		return nil, err
	}
	found := map[string]bool{}
	for _, name := range files {
		file, err := fs.ReadFile(schema.Contract(), name)
		if err != nil {
			return nil, err
		}
		var decoded any
		if err := json.Unmarshal(file, &decoded); err != nil {
			return nil, fmt.Errorf("%s: %w", name, err)
		}
		addIconProperties(decoded, found)
	}

	return found, nil
})

// addIconProperties adds to found each property under value, a decoded
// schema, whose own schema holds an icon.
func addIconProperties(value any, found map[string]bool) {
	switch value := value.(type) {
	case map[string]any:
		if properties, ok := value["properties"].(map[string]any); ok {
			for name, property := range properties {
				if holdsIcon(property) {
					found[name] = true
				}
			}
		}
		for _, nested := range value {
			addIconProperties(nested, found)
		}
	case []any:
		for _, nested := range value {
			addIconProperties(nested, found)
		}
	}
}

// holdsIcon reports whether node refers to the contract's Icon, itself, as
// the items or the values that it holds, or among its alternatives.
func holdsIcon(node any) bool {
	object, ok := node.(map[string]any)
	if !ok {
		return false
	}
	if ref, ok := object["$ref"].(string); ok && strings.HasSuffix(ref, "icons.schema.json#/$defs/Icon") {
		return true
	}
	if holdsIcon(object["items"]) || holdsIcon(object["additionalProperties"]) {
		return true
	}
	for _, key := range []string{"anyOf", "oneOf", "allOf"} {
		if alternatives, ok := object[key].([]any); ok && slices.ContainsFunc(alternatives, holdsIcon) {
			return true
		}
	}

	return false
}

// labeledParts is what holds actions and relationship selects that the
// panel checks at boot: a resource's, a page's or a dashboard's.
type labeledParts struct {
	owner   string
	actions []bind.ActionItem
	inputs  []bind.Input
}

// partsOf returns the actions and form fields of the panel's resources that
// booted, their relation managers, its pages, custom pages and dashboards.
func (p *Panel[U]) partsOf(booted map[AnyResource]bool) []labeledParts {
	var parts []labeledParts
	add := func(owner string, resource any) {
		part := labeledParts{owner: owner}
		if lists, ok := resource.(actionLists); ok {
			for place := range places {
				part.actions = append(part.actions, lists.boundActions(actionPlace(place))...)
			}
		}
		if form, ok := resource.(interface{ formInputs() []bind.Input }); ok {
			part.inputs = form.formInputs()
		}
		parts = append(parts, part)
	}
	for i, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i)
		owner := p.owner(resource.Labels().Slug+" resource", plugin)
		add(owner, resource)
		if managed, ok := resource.(interface{ relationManagers() []registeredManager }); ok {
			for _, entry := range managed.relationManagers() {
				if related, ok := p.resourceOf(entry.manager.relatedModel()); ok && booted[related] {
					add(owner+"'s "+entry.manager.name()+" relation manager", entry.manager.unbound(related))
				}
			}
		}
	}
	for _, page := range p.pages {
		if schemaPage, ok := page.(interface {
			boundHeaderActions() []bind.ActionItem
			formInputs() []bind.Input
		}); ok {
			parts = append(parts, labeledParts{p.owner(page.pageSlug()+" page", ""), schemaPage.boundHeaderActions(), schemaPage.formInputs()})
		}
	}
	for i, page := range p.customPages {
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.pages }, i)
		parts = append(parts, labeledParts{owner: p.owner(page.slug+" page", plugin), actions: page.bound})
	}
	for _, dashboard := range p.dashboards {
		if d, ok := dashboard.(interface {
			boundHeaderActions() []bind.ActionItem
			formInputs() []bind.Input
		}); ok {
			parts = append(parts, labeledParts{p.owner(dashboardName(dashboard), ""), d.boundHeaderActions(), d.formInputs()})
		}
	}

	return parts
}

// formInputs returns the fields of the page's form.
func (pg *Page[D, U]) formInputs() []bind.Input { return pg.inputs }

// boundHeaderActions returns the page's header actions.
func (pg *Page[D, U]) boundHeaderActions() []bind.ActionItem { return pg.boundHeader }

// formInputs returns the fields of the dashboard's filters.
func (d *Dashboard[U, F]) formInputs() []bind.Input { return d.form.Inputs }

// boundHeaderActions returns the dashboard's header actions.
func (d *Dashboard[U, F]) boundHeaderActions() []bind.ActionItem { return d.boundActions }

// partProblems returns the actions with an empty label, and the fields of
// their modals, and the relationship selects over a model that the panel
// has no resource of, whose scope and policy would bound what they offer.
func (p *Panel[U]) partProblems(booted map[AnyResource]bool) []error {
	var problems []error
	for _, part := range p.partsOf(booted) {
		var unlabeled []string
		for _, action := range bind.Actions(part.actions) {
			problems = append(problems, p.CheckImpersonation(part.owner, action)...)
			owner := "the action " + action.Schema.Name
			for _, component := range action.Schema.Schema {
				unlabeled = append(unlabeled, unlabeledFields(component, owner+"'s modal")...)
			}
			if strings.TrimSpace(action.Schema.Label) == "" && action.LabelKey == "" {
				unlabeled = append(unlabeled, owner)
			}
		}
		if len(unlabeled) > 0 {
			problems = append(problems, fmt.Errorf("halogen: %s has an empty label on %s: give each a label, as in Label(\"Publish\")", part.owner, strings.Join(unlabeled, ", ")))
		}
		for _, field := range unrelatedSelects(part.inputs, func(related reflect.Type) bool { _, ok := p.resourceOf(related); return ok }) {
			problems = append(problems, fmt.Errorf("halogen: %s: its %s field relates to %s, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes", part.owner, field.Field.Column, field.Related))
		}
	}

	return problems
}

// unrelatedSelects returns the relationship selects of inputs, and of their
// repeaters' and builders' items, whose related model has no resource.
func unrelatedSelects(inputs []bind.Input, hasResource func(reflect.Type) bool) []bind.Input {
	var found []bind.Input
	for _, input := range inputs {
		if input.Related != nil && !hasResource(input.Related) {
			found = append(found, input)
		}
		if input.Items != nil {
			for _, kind := range input.Items.Kinds {
				found = append(found, unrelatedSelects(kind.Inputs, hasResource)...)
			}
		}
	}

	return found
}

// unlabeledFields returns component, a field with an empty label, and the
// fields under it with one, each named with owner. A Hidden field shows
// nothing, so it needs no label.
func unlabeledFields(component schema.Component, owner string) []string {
	encoded, err := json.Marshal(component)
	if err != nil {
		return nil
	}
	var decoded any
	if err := json.Unmarshal(encoded, &decoded); err != nil {
		return nil
	}
	var found []string
	var walk func(value any)
	walk = func(value any) {
		switch value := value.(type) {
		case map[string]any:
			name, hasName := value["name"].(string)
			label, hasLabel := value["label"].(string)
			if kind, _ := value["component"].(string); hasName && hasLabel && kind != "Hidden" && strings.TrimSpace(label) == "" {
				found = append(found, fmt.Sprintf("%s's %s (%s)", owner, name, kind))
			}
			if children, ok := value["children"].([]any); ok {
				for _, child := range children {
					walk(child)
				}
			}
		}
	}
	walk(decoded)

	return found
}
