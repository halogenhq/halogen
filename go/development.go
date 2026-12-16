package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/development"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
)

type developedPanel interface{ development() development.Panel }

func init() {
	development.Version = ownVersion
	development.Panels = func(ctx context.Context) []development.Panel {
		var found []development.Panel
		for _, panel := range registry.From(ctx).All() {
			if panel, ok := panel.(developedPanel); ok {
				found = append(found, panel.development())
			}
		}

		return found
	}
}

func (p *Panel[U]) development() development.Panel {
	return development.Panel{
		ID:         p.id,
		Summary:    func(ctx context.Context) development.Summary { return p.developmentSummary(p.developing(ctx)) },
		Describe:   p.describeResource,
		PageSchema: p.pageSchema,
		Checkup:    p.Checkup,
	}
}

// The panel's own locale: its LocaleFunc reads a request.
func (p *Panel[U]) developmentOrigin() origin {
	return origin{
		Panel:            p.id,
		Locale:           p.languages.panelLocale,
		Timezone:         p.languages.zone.String(),
		FormattingLocale: p.languages.formattingLocale,
	}
}

func (p *Panel[U]) developing(ctx context.Context) context.Context {
	ctx = p.developmentOrigin().enter(ctx)

	return context.WithValue(bind.WithFormDefaults(ctx, p.formDefaults), panelKey{}, requestPanel(p))
}

func (p *Panel[U]) developmentSummary(ctx context.Context) development.Summary {
	summary := development.Summary{
		ID:        p.id,
		Path:      p.path,
		Domain:    p.serving.domain,
		Tenancy:   p.tenancy != nil,
		Plugins:   []development.Plugin{},
		Resources: []development.Resource{},
	}
	if p.renderer != nil {
		summary.Renderer = p.renderer.Bundle().ID
	}
	for _, plugin := range p.pluginReports() {
		summary.Plugins = append(summary.Plugins, development.Plugin{ID: plugin.ID, Name: plugin.Name, Version: plugin.Version})
	}
	for _, resource := range p.resources {
		summary.Resources = append(summary.Resources, resource.development(ctx))
	}

	return summary
}

func (p *Panel[U]) developed(slug string) (resourceFor[U], error) {
	for _, resource := range p.resources {
		if resource.Labels().Slug == slug {
			return resource, nil
		}
	}

	return nil, development.Refusal(fmt.Sprintf("The panel `%s` has no resource `%s`. Find one with `list-resources`.", p.id, slug))
}

func (p *Panel[U]) describeResource(ctx context.Context, slug string) (development.Description, error) {
	ctx = p.developing(ctx)
	resource, err := p.developed(slug)
	if err != nil {
		return development.Description{}, err
	}
	described := development.Description{
		Panel:     p.id,
		Resource:  resource.development(ctx),
		Widgets:   []development.Widget{},
		Abilities: resource.componentAbilities(),
	}
	if described.Schema, err = resource.developmentSchema(ctx); err != nil {
		return development.Description{}, err
	}
	pg := &resourcePages[U]{panel: p, resource: resource}
	for place, into := range map[actionPlace]*[]schema.ActionItem{
		placeIndexHeader:  &described.HeaderActions.Index,
		placeCreateHeader: &described.HeaderActions.Create,
		placeEditHeader:   &described.HeaderActions.Edit,
		placeViewHeader:   &described.HeaderActions.View,
	} {
		if *into, err = actionSchema(ctx, pg.placed(place)); err != nil {
			return development.Description{}, err
		}
	}
	header, footer := resource.placedWidgets()
	for _, widget := range header {
		described.Widgets = append(described.Widgets, development.Widget{Name: widget.Name, Component: widget.Component, Place: "header"})
	}
	for _, widget := range footer {
		described.Widgets = append(described.Widgets, development.Widget{Name: widget.Name, Component: widget.Component, Place: "footer"})
	}

	return described, nil
}

func (p *Panel[U]) pageSchema(ctx context.Context, slug, page, key string) (development.PageSchema, error) {
	refused := func(format string, values ...any) (development.PageSchema, error) {
		return development.PageSchema{}, development.Refusal(fmt.Sprintf(format, values...))
	}
	resource, err := p.developed(slug)
	if err != nil {
		return development.PageSchema{}, err
	}
	if pages := resource.developmentPages(); !slices.Contains(pages, page) {
		return refused("The resource `%s` has no `%s` page. Its pages: %s.", slug, page, strings.Join(pages, ", "))
	}
	user, err := userOfKey[U](ctx, key)
	if err != nil {
		return development.PageSchema{}, err
	}
	if user == nil {
		return refused("The panel `%s` has no user with the key `%s`.", p.id, key)
	}
	_, req, err := restoreRequest(ctx, p.developmentOrigin(), user)
	if err != nil {
		return development.PageSchema{}, err
	}
	if allowed, err := isAllowed(auth.Authorize(req, p.access())); err != nil {
		return development.PageSchema{}, err
	} else if !allowed {
		return refused("The panel `%s` doesn't let the user `%s` in.", p.id, key)
	}
	if p.tenancy != nil {
		current, ok, err := p.tenancy.defaultTenant(req, user)
		if err != nil {
			return development.PageSchema{}, err
		}
		if !ok {
			return refused("The user `%s` has no tenant in the panel `%s`.", key, p.id)
		}
		req = req.WithContext(p.withTenant(req.Context(), current))
		req.SetPathValue("tenant", current.Segment)
	}
	pg := &resourcePages[U]{panel: p, resource: resource}
	shown := development.PageSchema{Panel: p.id, Resource: slug, Page: page, DefaultFuncColumns: resource.defaultFuncColumns()}
	opens, place := true, placeIndexHeader
	switch page {
	case "index":
		opens, err = isAllowed(resource.authorizeViewAny(req))
	case "create":
		place = placeCreateHeader
		opens, err = isAllowed(resource.authorizeCreate(req))
	case "edit":
		place = placeEditHeader
	case "view":
		place = placeViewHeader
	}
	if err != nil {
		return development.PageSchema{}, err
	}
	if !opens {
		return refused("The resource's policy doesn't let the user `%s` open its `%s` page.", key, page)
	}
	answer, err := resource.schemaAnswer(req)
	if err != nil {
		return development.PageSchema{}, err
	}
	changes := schemaChanges{Crumb: pg.clusterCrumb(req)}
	if page == "view" {
		infolist, err := resource.infolistFor(req)
		if err != nil {
			return development.PageSchema{}, err
		}
		if infolist != nil {
			changes = schemaChanges{Infolist: infolist}
		}
	}
	if shown.Schema, err = answer.changed(changes); err != nil {
		return development.PageSchema{}, err
	}
	p.broadcasting.liveTable(&shown.Schema.Table)
	shown.HeaderActions, err = actionSchema(req, pg.placed(place))

	return shown, err
}

// A key that the column can't hold is no user's, where PostgreSQL fails on it.
func userOfKey[U auth.Authenticatable](ctx context.Context, key string) (*U, error) {
	of, err := keyFieldType[U]()
	if err != nil || len(parsedKeys(of, []string{key})) == 0 {
		return nil, err
	}

	return (auth.ModelUsers[U]{}).Find(ctx, key)
}

func (r *Resource[M, U]) development(ctx context.Context) development.Resource {
	summary := development.Resource{
		Slug:             r.labels.Slug,
		Model:            bind.TypeName(reflect.TypeFor[M]()),
		Label:            r.labels.In(ctx).NavigationLabel,
		Pages:            r.developmentPages(),
		RelationManagers: []development.RelationManager{},
		Policy:           r.policyFunctions(),
	}
	if parent, ok := r.parentLabels(); ok {
		summary.Parent = parent.Slug
	}
	for _, entry := range r.relationManagers() {
		tab := entry.manager.tab(ctx)
		summary.RelationManagers = append(summary.RelationManagers, development.RelationManager{Name: entry.manager.name(), Label: tab.Label})
	}

	return summary
}

func (r *Resource[M, U]) developmentPages() []string {
	pages := []string{"index"}
	if !r.simple && !r.withoutCreate {
		pages = append(pages, "create")
	}
	if !r.simple && !r.withoutEdit {
		pages = append(pages, "edit")
	}
	if !r.withoutView {
		pages = append(pages, "view")
	}

	return pages
}

// What the code declares, in the panel's locale, before any user's policies narrow it.
func (r *Resource[M, U]) developmentSchema(ctx context.Context) (schema.Resource, error) {
	d := r.declaration()
	labels := d.labels.In(ctx)
	answer := schemaAnswer{
		Slug: d.schema.Slug, Breadcrumbs: d.schema.Breadcrumbs,
		ModelLabel: labels.ModelLabel, PluralModelLabel: labels.PluralModelLabel, NavigationLabel: labels.NavigationLabel,
	}
	var err error
	if answer.Table, err = bind.ResolveTable(ctx, d.tableAdjustments); err != nil {
		return schema.Resource{}, err
	}
	if answer.Added, err = r.additions(ctx); err != nil {
		return schema.Resource{}, err
	}
	if answer.RecordActions, err = answerActions(ctx, d.recordActions); err != nil {
		return schema.Resource{}, err
	}
	if answer.ToolbarActions, err = answerActions(ctx, d.toolbarActions); err != nil {
		return schema.Resource{}, err
	}
	if d.export != nil {
		answer.ExportLabels = d.export.Labels(ctx)
	}
	if d.imports != nil {
		answer.ImportLabels = d.imports.Labels(ctx)
	}
	if answer.Form.Adjusted, err = bind.ResolveAdjustments(ctx, forEveryone(d.adjustments)); err != nil {
		return schema.Resource{}, err
	}
	declared, err := d.build(&answer)
	if err != nil {
		return schema.Resource{}, err
	}
	if infolist := r.entries.infolist; infolist != nil {
		adjusted, err := bind.Adjust(ctx, forEveryone(infolist.Adjustments), schema.Form{Columns: infolist.Schema.Columns, Components: infolist.Schema.Components})
		if err != nil {
			return schema.Resource{}, err
		}
		declared.Infolist = &schema.Infolist{Columns: infolist.Schema.Columns, Components: adjusted.Components}
	}

	return declared, nil
}

func forEveryone(adjustments []bind.Adjustment) []bind.Adjustment {
	adjustments = slices.Clone(adjustments)
	for i := range adjustments {
		adjustments[i].VisibleFor = nil
	}

	return adjustments
}

// The View page's infolist for the user on ctx, before its record hides any of it.
func (r *Resource[M, U]) infolistFor(ctx context.Context) (*schema.Infolist, error) {
	infolist := r.entries.infolist
	if infolist == nil {
		return nil, nil
	}
	adjusted, err := bind.Adjust(ctx, infolist.Adjustments, schema.Form{Columns: infolist.Schema.Columns, Components: infolist.Schema.Components})
	if err != nil {
		return nil, err
	}
	hidden := map[string]bool{}
	for _, entry := range infolist.Entries {
		if entry.VisibleFor == nil {
			continue
		}
		visible, err := entry.VisibleFor.Allows(ctx)
		if err != nil {
			return nil, err
		}
		hidden[entry.Name] = !visible
	}
	components, err := bind.ShownComponents(adjusted.Components, hidden, nil)

	return &schema.Infolist{Columns: infolist.Schema.Columns, Components: components}, err
}

func (r *Resource[M, U]) componentAbilities() []development.ComponentAbility {
	abilities := inputAbilities("", r.inputs)
	for _, column := range r.declared.Table.Columns {
		var name string
		if json.Unmarshal(column.Props["name"], &name) == nil {
			abilities = append(abilities, abilitiesOf("column", name, "visible", r.list.VisibleFor[name])...)
		}
	}
	if r.entries.infolist != nil {
		for _, entry := range r.entries.infolist.Entries {
			abilities = append(abilities, abilitiesOf("entry", entry.Name, "visible", entry.VisibleFor)...)
		}
	}

	return abilities
}

// An item's field is named under its list, as tiers.price, or tiers.paid.price in the block paid of a builder.
func inputAbilities(under string, inputs []bind.Input) []development.ComponentAbility {
	abilities := []development.ComponentAbility{}
	for _, input := range inputs {
		name := under + input.Field.Column
		abilities = append(abilities, abilitiesOf("field", name, "visible", input.VisibleFor)...)
		abilities = append(abilities, abilitiesOf("field", name, "editable", input.EditableFor)...)
		if input.Items == nil {
			continue
		}
		for _, kind := range input.Items.Kinds {
			item := name + "."
			if kind.Block != "" {
				item += kind.Block + "."
			}
			abilities = append(abilities, inputAbilities(item, kind.Inputs)...)
		}
	}

	return abilities
}

func abilitiesOf(component, name, decides string, ability *bind.Ability) []development.ComponentAbility {
	if ability == nil {
		return nil
	}
	var abilities []development.ComponentAbility
	for _, function := range ability.Functions {
		abilities = append(abilities, development.ComponentAbility{Component: component, Name: name, Decides: decides, Method: function})
	}

	return abilities
}
