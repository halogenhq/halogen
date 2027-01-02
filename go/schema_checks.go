package halogen

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"reflect"
	"slices"
	"strings"
	"sync"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/enums"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

type declaredSchema struct {
	site  callsite.Site
	owner string
	value any
}

func (p *panel) declaredSchemas(booted map[*resource]bool) []declaredSchema {
	declared := []declaredSchema{{p.site, fmt.Sprintf("the %s panel", p.id), p.shell.brand}}
	for _, group := range p.shell.groups {
		declared = append(declared, declaredSchema{p.site, fmt.Sprintf("the %s panel's %s navigation group", p.id, group.Label.English()), group.Schema(context.Background())})
	}
	for i, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i)
		owner := p.owner(resource.Labels().Slug+" resource", plugin)
		declared = append(declared, declaredSchema{resource.site, owner, resource.declaredSchema()}, navigationIcons(resource.site, owner, resource.navigation.icon, resource.navigation.active))
		for _, list := range resource.resolved.lensLists {
			owner := list.lensOwner(owner)
			declared = append(declared, declaredSchema{list.site, owner, list.resolved.declared.Table}, navigationIcons(list.site, owner, list.lens.icon, ""))
		}
		for _, entry := range resource.relationManagers() {
			related, ok := p.resourceOf(entry.manager.relatedModel())
			if !ok || !booted[related] {
				continue
			}
			if inner := entry.manager.unbound(related); inner != nil {
				declared = append(declared, declaredSchema{entry.manager.site, owner + "'s " + entry.manager.name() + " relation manager", inner.declaredSchema()})
			}
		}
	}
	for _, page := range p.pages {
		owner := p.owner(page.path()+" page", "")
		declared = append(declared, declaredSchema{page.site, owner, page.declared}, navigationIcons(page.site, owner, page.navigation.icon, page.navigation.active))
	}
	for _, page := range p.customPages {
		declared = append(declared, navigationIcons(page.site, p.owner(page.slug+" page", ""), page.navigation.icon, page.navigation.active))
	}
	for _, dashboard := range p.dashboards {
		owner := p.owner(dashboardName(dashboard), "")
		declared = append(declared, declaredSchema{dashboard.site, owner, dashboard.form.Schema}, navigationIcons(dashboard.site, owner, dashboard.navigationIcon, dashboard.navigationActiveIcon))
	}
	for _, cluster := range p.clusters() {
		declared = append(declared, navigationIcons(cluster.site, p.owner(cluster.slug+" cluster", ""), cluster.icon, ""))
	}
	for _, set := range p.look.iconSets {
		declared = append(declared, declaredSchema{p.site, fmt.Sprintf("the %s panel's icon set %s", p.id, set.id), schema.Panel{Icons: set.icons}})
	}

	return declared
}

func navigationIcons(site callsite.Site, owner string, icon, active schema.Icon) declaredSchema {
	return declaredSchema{site, owner, schema.NavigationItem{Icon: icon, ActiveIcon: active}}
}

// What else holds enums: the settings that no part's schema shows until a request, the actions and the widgets.
func (p *panel) declaredSettings(booted map[*resource]bool) []declaredSchema {
	look := schema.Panel{
		NotificationsPosition: p.notifications.toasts,
		DatabaseNotifications: &schema.DatabaseNotifications{Position: p.notifications.position},
	}
	if p.look.sidebar != nil {
		look.Sidebar = p.look.sidebar.schema
	}
	owner := fmt.Sprintf("the %s panel", p.id)
	declared := []declaredSchema{{p.site, owner, look}, {p.site, owner, p.look.defaultMode}}
	for _, part := range p.partsOf(booted) {
		for _, item := range part.actions {
			declared = append(declared, actionSchemas(p.site, part.owner, item)...)
		}
	}
	for _, item := range slices.Concat(slices.Concat(p.shell.menu...), p.tenantOptions.menuItems) {
		if action := cmp.Or(p.shell.menuActions[item], p.tenantOptions.menuActions[item]); action != nil {
			declared = append(declared, actionSchemas(item.Site, p.owner("menu", ""), bind.ActionItem{Action: action})...)
		}
	}
	for i, hook := range p.renderHooks {
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.hooks }, i)
		declared = append(declared, declaredSchema{hook.site, p.owner("render hook of "+hook.item.Component, plugin), hook.item})
	}
	placed := func(owner string, widgets []bind.Widget) {
		for _, widget := range widgets {
			declared = append(declared, declaredSchema{widget.Site, owner + "'s " + widget.Name + " widget", schema.Widget{ColumnSpan: widget.ColumnSpan, VisibleFrom: widget.VisibleFrom}})
		}
	}
	for i, resource := range p.resources {
		if booted[resource] {
			header, footer := resource.placedWidgets()
			owner := p.owner(resource.Labels().Slug+" resource", p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i))
			placed(owner, slices.Concat(header, footer))
		}
	}
	for _, page := range p.pages {
		owner := p.owner(page.path()+" page", "")
		declared = append(declared, declaredSchema{page.site, owner, page.maxContentWidth})
		placed(owner, slices.Concat(page.boundWidgets[0], page.boundWidgets[1]))
	}
	for _, page := range p.customPages {
		declared = append(declared, declaredSchema{page.site, p.owner(page.slug+" page", ""), page.width})
	}
	for _, dashboard := range p.dashboards {
		owner := p.owner(dashboardName(dashboard), "")
		declared = append(declared, declaredSchema{dashboard.site, owner, dashboard.columns})
		placed(owner, dashboard.boundWidgets)
	}
	placed(fmt.Sprintf("the %s panel", p.id), p.boundWidgets)

	return declared
}

func actionSchemas(site callsite.Site, owner string, item bind.ActionItem) []declaredSchema {
	if item.Group != nil {
		declared := []declaredSchema{{site, owner, item.Group.Schema}}
		for _, item := range item.Group.Items {
			declared = append(declared, actionSchemas(site, owner, item)...)
		}

		return declared
	}
	if item.Action == nil {
		return nil
	}
	named := fmt.Sprintf("%s: the %s action", owner, item.Action.Schema.Name)
	declared := []declaredSchema{{item.Action.Site, named, item.Action.Schema}}
	for _, footer := range item.Action.Footers {
		declared = append(declared, declaredSchema{footer.Site, named, footer.Schema})
	}

	return declared
}

func (p *panel) enumProblems(booted map[*resource]bool) []error {
	var problems []error
	for _, declared := range slices.Concat(p.declaredSchemas(booted), p.declaredSettings(booted)) {
		problems = append(problems, declared.site.At(callsite.Within("halogen: "+declared.owner, errors.Join(enums.In(declared.value)...))))
	}

	return problems
}

func dashboardName(dashboard *dashboard) string {
	if dashboard.isHome() {
		return "home dashboard"
	}

	return fmt.Sprintf("dashboard at %q", dashboard.path())
}

func (r *resource) declaredSchema() any {
	return r.resolved.declared
}

func (p *panel) schemaProblems(booted map[*resource]bool) []error {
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
				problems = append(problems, declared.site.At(fmt.Errorf("halogen: %s names the color %s, whose name isn't in kebab case: name it with schema.CustomColor, such as schema.CustomColor(\"teal\")", declared.owner, color)))
			default:
				problems = append(problems, declared.site.At(fmt.Errorf("halogen: %s names the color %s, which the panel doesn't register: add it to the panel's colors, as NewColors().Register(%q, \"#0d9488\")", declared.owner, name, name)))
			}
		}
		for _, icon := range slices.Sorted(maps.Keys(icons)) {
			name, custom := strings.CutPrefix(icon, "custom:")
			switch {
			case custom && !names.IsKebab(name):
				problems = append(problems, declared.site.At(fmt.Errorf("halogen: %s names the custom icon %q, whose name isn't in kebab case: name it with schema.CustomIcon, such as schema.CustomIcon(\"shop-mark\")", declared.owner, name)))
			case !custom && !slices.Contains(lucide, icon):
				problems = append(problems, declared.site.At(fmt.Errorf("halogen: %s names the icon %q, which isn't one of Lucide %s's: use a name that lucide.dev lists, or register a custom icon and name it with schema.CustomIcon", declared.owner, icon, schema.LucideVersion)))
			}
		}
	}

	return problems
}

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

// What holds actions and relationship selects that the panel checks at boot.
type labeledParts struct {
	owner string
	// Whether owner is a page, whose actions have no route for an option form.
	page    bool
	actions []bind.ActionItem
	inputs  []bind.Input
	filters []bind.Filter
	links   []bind.RelatedLink
	peeks   []bind.RelatedPeek
}

func (p *panel) partsOf(booted map[*resource]bool) []labeledParts {
	var parts []labeledParts
	add := func(owner string, resource *resource) {
		if resource == nil {
			return
		}
		part := labeledParts{owner: owner, inputs: resource.formInputs(), filters: resource.resolved.list.Filters, links: resource.resolved.list.RelatedLinks, peeks: resource.peeks()}
		for place := range places {
			part.actions = append(part.actions, resource.boundActions(actionPlace(place))...)
		}
		for _, options := range resource.dialogOptions() {
			part.actions = append(part.actions, bind.ActionItem{Action: options.Action})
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
		// Its actions and its form are the resource's, which are checked there.
		for _, list := range resource.resolved.lensLists {
			parts = append(parts, labeledParts{owner: list.lensOwner(owner), filters: list.resolved.list.Filters, links: list.resolved.list.RelatedLinks, peeks: list.resolved.list.RelatedPeeks})
		}
		for _, entry := range resource.relationManagers() {
			if related, ok := p.resourceOf(entry.manager.relatedModel()); ok && booted[related] {
				add(owner+"'s "+entry.manager.name()+" relation manager", entry.manager.unbound(related))
			}
		}
	}
	for _, page := range p.pages {
		parts = append(parts, labeledParts{owner: p.owner(page.path()+" page", ""), page: true, actions: page.boundHeader, inputs: page.inputs})
	}
	for i, page := range p.customPages {
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.pages }, i)
		parts = append(parts, labeledParts{owner: p.owner(page.slug+" page", plugin), page: true, actions: page.bound})
	}
	for _, dashboard := range p.dashboards {
		parts = append(parts, labeledParts{owner: p.owner(dashboardName(dashboard), ""), page: true, actions: dashboard.boundActions, inputs: dashboard.form.Inputs})
	}

	return parts
}

// A select's records are bounded by the scope and the policy of their model's resource, so the panel needs one.
func (p *panel) partProblems(booted map[*resource]bool) []error {
	problems := p.menuModalProblems()
	for _, part := range p.partsOf(booted) {
		problems = append(problems, p.modalProblems(part.owner, bind.Actions(part.actions))...)
		if part.page {
			problems = append(problems, optionFormProblems(part.owner, bind.Actions(part.actions))...)
		}
		var unlabeled []string
		for _, action := range bind.Actions(part.actions) {
			if p.account.guard != nil && action.Impersonates {
				problems = append(problems, fmt.Errorf("halogen: %s offers ImpersonateAction, which needs Laravel's session guard: drop it, since the panel has Guard", part.owner))
			} else {
				problems = append(problems, p.accounts.CheckImpersonation(part.owner, action)...)
			}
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
		for _, children := range unrelatedChildren(part.inputs, p.hasResourceOf) {
			what := "repeater writes the records of"
			if children.One() {
				what = "relationship's layout writes a record of"
			}
			problems = append(problems, fmt.Errorf("halogen: %s: its %s %s %s, which the panel has no resource of: %s, whose policy decides who writes them", part.owner, children.Relation.Name, what, children.Relation.Related, p.withResourceOf(children.Relation.Related)))
		}
		for _, field := range unrelatedSelects(part.inputs, p.hasResourceOf) {
			problems = append(problems, fmt.Errorf("halogen: %s: its %s field relates to %s, which the panel has no resource of: %s, whose query scope and policy bound the records it offers and writes", part.owner, field.Field.Column, field.Related, p.withResourceOf(field.Related)))
		}
		for _, filter := range part.filters {
			for _, field := range unrelatedSelects(filter.Inputs, p.hasResourceOf) {
				problems = append(problems, fmt.Errorf("halogen: %s: its %s filter's %s field relates to %s, which the panel has no resource of: %s, whose query scope and policy bound the records it offers", part.owner, filter.Name, field.Field.Column, field.Related, p.withResourceOf(field.Related)))
			}
		}
		problems = append(problems, p.linkProblems(part.owner, part.links)...)
		problems = append(problems, p.peekProblems(part.owner, part.peeks)...)
	}

	return problems
}

// The menus' actions and the multi-factor providers' stand on no page.
func (p *panel) menuModalProblems() []error {
	byName := func(actions map[*bind.MenuItem]*bind.Action) []*bind.Action {
		return slices.SortedFunc(maps.Values(actions), func(a, b *bind.Action) int { return strings.Compare(a.Schema.Name, b.Schema.Name) })
	}
	var problems []error
	check := func(owner string, actions []*bind.Action) {
		problems = append(problems, p.modalProblems(owner, actions)...)
		problems = append(problems, optionFormProblems(owner, actions)...)
	}
	check(p.owner("user menu", ""), byName(p.shell.menuActions))
	check(p.owner("tenant menu", ""), byName(p.tenantOptions.menuActions))
	for _, id := range slices.Sorted(maps.Keys(p.factorActions)) {
		check(p.owner("multi-factor authentication provider "+id, ""), p.factorActions[id])
	}

	return problems
}

func optionFormProblems(owner string, actions []*bind.Action) []error {
	var problems []error
	for _, action := range actions {
		for _, problem := range bind.OptionFormProblems(action.Inputs, fmt.Sprintf("the %s action's modal", action.Schema.Name)) {
			problems = append(problems, callsite.Within("halogen: "+owner, problem))
		}
		problems = append(problems, optionFormProblems(owner, action.Footers)...)
	}

	return problems
}

func (p *panel) modalProblems(owner string, actions []*bind.Action) []error {
	var problems []error
	for _, action := range actions {
		for _, field := range unrelatedSelects(action.Inputs, p.hasResourceOf) {
			problems = append(problems, fmt.Errorf("halogen: %s: the %s action's %s field relates to %s, which the panel has no resource of: %s, whose query scope and policy bound the records it offers", owner, action.Schema.Name, field.Field.Column, field.Related, p.withResourceOf(field.Related)))
		}
		for _, problem := range narrowingProblems(action.Inputs, p.users.Type()) {
			problems = append(problems, callsite.Within(fmt.Sprintf("halogen: %s: the %s action's modal", owner, action.Schema.Name), problem))
		}
		problems = append(problems, p.modalProblems(owner, action.Footers)...)
	}

	return problems
}

// withResourceOf says what gives the panel a resource of model: the command boots the panel too, which the
// declaration that needs the resource stops.
func (p *panel) withResourceOf(model reflect.Type) string {
	return "take it out, run `" + p.resourceCommand(model) + "` and put it back beside that resource"
}

func (p *panel) resourceCommand(model reflect.Type) string {
	command := "laravel make:halogen-resource " + model.Name()
	if p.id != "admin" {
		command += " --dir " + p.id
	}

	return command
}

func unrelatedChildren(inputs []bind.Input, hasResource func(reflect.Type) bool) []*bind.Children {
	var found []*bind.Children
	for _, input := range inputs {
		if input.Children == nil {
			continue
		}
		if !hasResource(input.Children.Relation.Related) {
			found = append(found, input.Children)
		}
		found = append(found, unrelatedChildren(input.Children.Inputs, hasResource)...)
	}

	return found
}

func unrelatedSelects(inputs []bind.Input, hasResource func(reflect.Type) bool) []bind.Input {
	var found []bind.Input
	for _, input := range inputs {
		for _, input := range input.Selects() {
			if !hasResource(input.Related) {
				found = append(found, input)
			}
		}
		if input.Items != nil {
			for _, kind := range input.Items.Kinds {
				found = append(found, unrelatedSelects(kind.Inputs, hasResource)...)
			}
		}
	}

	return found
}

// A Hidden field shows nothing, so it needs no label.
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
