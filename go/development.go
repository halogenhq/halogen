package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/development"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
)

func init() {
	development.Version = ownVersion
	development.Panels = func(ctx context.Context) []development.Panel {
		var found []development.Panel
		for _, registered := range registry.From(ctx).All() {
			if p, ok := registered.(*panel); ok {
				found = append(found, p.development())
			}
		}

		return found
	}
}

func (p *panel) development() development.Panel {
	return development.Panel{
		ID:         p.id,
		Summary:    func(ctx context.Context) development.Summary { return p.developmentSummary(p.developing(ctx)) },
		Describe:   p.describeResource,
		PageSchema: p.pageSchema,
		Checkup:    p.Checkup,
	}
}

// The panel's own locale: its LocaleFunc reads a request.
func (p *panel) developmentOrigin() origin {
	return origin{
		Panel:            p.id,
		Locale:           p.languages.panelLocale,
		Timezone:         p.languages.zone.String(),
		FormattingLocale: p.languages.formattingLocale,
	}
}

// What developing marks: the panel as its code declares it, which no user looks at.
type declaredKey struct{}

func (p *panel) developing(ctx context.Context) context.Context {
	ctx = p.languages.carry(p.developmentOrigin().enter(ctx))
	ctx = context.WithValue(ctx, declaredKey{}, true)

	return context.WithValue(p.forms(ctx, ""), panelKey{}, p)
}

func (p *panel) developmentSummary(ctx context.Context) development.Summary {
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
		summary.Resources = append(summary.Resources, resource.development(ctx, p))
	}

	return summary
}

func (p *panel) developed(slug string) (*resource, error) {
	for _, resource := range p.resources {
		if resource.Labels().Slug == slug {
			return resource, nil
		}
	}

	return nil, development.Refusal(fmt.Sprintf("The panel `%s` has no resource `%s`. Find one with `list-resources`.", p.id, slug))
}

func (p *panel) describeResource(ctx context.Context, slug string) (development.Description, error) {
	ctx = p.developing(ctx)
	resource, err := p.developed(slug)
	if err != nil {
		return development.Description{}, err
	}
	described := development.Description{
		Panel:     p.id,
		Resource:  resource.development(ctx, p),
		Widgets:   []development.Widget{},
		Abilities: resource.componentAbilities(),
	}
	if described.Schema, err = resource.developmentSchema(ctx); err != nil {
		return development.Description{}, err
	}
	pg := &resourcePages{panel: p, resource: resource}
	if described.JSONSchemas, err = pg.developmentInputs(ctx, described.Schema); err != nil {
		return development.Description{}, err
	}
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

// The development server's command is one unit of work, where each call reads what changed since the one before.
type developmentCallKey struct{}

func (p *panel) pageSchema(ctx context.Context, slug, page, key string) (development.PageSchema, error) {
	ctx = context.WithValue(ctx, developmentCallKey{}, new(bool))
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
	user, err := p.userOfKey(ctx, key)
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
	if allowed, err := p.access.Allows(req); err != nil {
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
	pg := &resourcePages{panel: p, resource: resource}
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
	if shown.Schema, err = answer.changed(schemaChanges{Crumbs: pg.crumbs(req)}); err != nil {
		return development.PageSchema{}, err
	}
	p.broadcasting.liveTable(&shown.Schema.Table)
	shown.HeaderActions, err = actionSchema(req, pg.placed(place))

	return shown, err
}

// A key that the column can't hold is no user's, where PostgreSQL fails on it.
func (p *panel) userOfKey(ctx context.Context, key string) (auth.Authenticatable, error) {
	of, err := keyFieldType(p.users.Type())
	if err != nil || len(bind.ParsedKeys([]string{key}, of)) == 0 {
		return nil, err
	}

	return p.users.Find(ctx, key)
}

func (r *resource) development(ctx context.Context, p *panel) development.Resource {
	summary := development.Resource{
		Slug:             r.labels.Slug,
		Model:            bind.TypeName(r.model.Type()),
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
	summary.AIAccess = developedAccess(r.exposure(p, bind.InterfaceAI))
	summary.APIAccess = developedAccess(r.resolved.exposures[bind.InterfaceAPI])

	return summary
}

func developedAccess(exposure bind.Exposure) *development.Access {
	if !exposure.IsOpen() {
		return nil
	}
	access := &development.Access{
		Operations:       []string{},
		Actions:          actionNames(exposure.Actions),
		BulkActions:      actionNames(exposure.BulkActions),
		RelationManagers: append([]string{}, exposure.RelationManagers...),
		ExcludedFields:   []string{},
	}
	if kept := exposure.KeptOut; kept != nil {
		access.ExcludedFields = append(access.ExcludedFields, kept.Fields...)
	}
	for _, operation := range []struct {
		opens bool
		name  string
	}{{exposure.Reads, "read"}, {exposure.Creates, "create"}, {exposure.Updates, "update"}, {exposure.Deletes, "delete"}} {
		if operation.opens {
			access.Operations = append(access.Operations, operation.name)
		}
	}

	return access
}

func actionNames(refs []bind.ActionRef) []string {
	names := []string{}
	for _, ref := range refs {
		names = append(names, ref.Name)
	}

	return names
}

func (r *resource) developmentPages() []string {
	if !r.hasPages() {
		return []string{}
	}
	pages := []string{"index"}
	if !r.simple && !r.pages.withoutCreate {
		pages = append(pages, "create")
	}
	if !r.simple && !r.pages.withoutEdit {
		pages = append(pages, "edit")
	}
	if !r.pages.withoutView {
		pages = append(pages, "view")
	}

	return pages
}

// What the code declares, in the panel's locale, before any user's policies narrow it.
func (r *resource) developmentSchema(ctx context.Context) (schema.Resource, error) {
	d := r.declaration()
	labels := d.labels.In(ctx)
	answer := schemaAnswer{
		Slug: d.schema.Slug, Breadcrumbs: d.schema.Breadcrumbs,
		ModelLabel: labels.ModelLabel, PluralModelLabel: labels.PluralModelLabel, NavigationLabel: labels.NavigationLabel,
	}
	var err error
	adjustments := slices.Clone(d.tableAdjustments)
	for i := range adjustments {
		adjustments[i].Form, adjustments[i].Fields = forEveryone(adjustments[i].Form), nil
	}
	if answer.Table, err = bind.ResolveTable(ctx, adjustments); err != nil {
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
	answer.Exports, answer.Imports = d.export != nil, d.imports != nil
	if err := answer.transfers(ctx, d); err != nil {
		return schema.Resource{}, err
	}
	if answer.Form.Adjusted, err = bind.ResolveAdjustments(ctx, forEveryone(d.adjustments)); err != nil {
		return schema.Resource{}, err
	}
	for _, button := range d.saveButtons {
		button.VisibleFor = nil
		shown, err := bind.ResolveSaveButtons(ctx, []bind.SaveButton{button})
		if err != nil {
			return schema.Resource{}, err
		}
		answer.Form.SaveButtons = append(answer.Form.SaveButtons, shown...)
	}
	declared, err := d.build(&answer)
	if err != nil {
		return schema.Resource{}, err
	}
	if infolist := r.resolved.entries.infolist; infolist != nil {
		adjusted, err := bind.Adjust(ctx, forEveryone(infolist.Adjustments), schema.Form{Columns: infolist.Schema.Columns, Components: infolist.Schema.Components})
		if err != nil {
			return schema.Resource{}, err
		}
		declared.Infolist = &schema.Infolist{Columns: infolist.Schema.Columns, Components: adjusted.Components}
	}

	return declared, nil
}

// developmentInputs are the JSON Schemas of what the resource takes, as declared shows its form and filters.
func (pg *resourcePages) developmentInputs(ctx context.Context, declared schema.Resource) (development.JSONSchemas, error) {
	res := pg.resource
	everyone := func([]bind.Input) (bind.Access, error) { return bind.Access{}, nil }
	schemas := development.JSONSchemas{Actions: map[string]map[string]any{}, BulkActions: map[string]map[string]any{}}
	if res.hasPages() {
		props := fieldProps(declared.Form.Components)
		create, _ := writeSchemaOf(res.resolved.inputs, props, bind.Access{}, nil, schema.OperationCreate)
		update, _ := writeSchemaOf(res.resolved.inputs, props, bind.Access{}, nil, schema.OperationEdit)
		schemas.Create, schemas.Update = create.document(), update.document()
	} else {
		schemas.Create, schemas.Update = res.inputWriteSchema().document(), res.inputWriteSchema().document()
	}
	var err error
	if schemas.Filters, err = (exposed{panel: pg.panel, resource: res}).filterSchemas(res.listIn(ctx), declared.Table.Filters, everyone); err != nil {
		return schemas, err
	}
	for _, place := range []actionPlace{placeRecord, placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placeToolbar} {
		for _, action := range bind.Actions(pg.placed(place)) {
			modal, err := bind.Adjust(ctx, forEveryone(action.Adjustments), schema.Form{Components: action.Schema.Schema})
			if err != nil {
				return schemas, err
			}
			input, _ := writeSchemaOf(action.Inputs, fieldProps(modal.Components), bind.Access{}, nil, schema.OperationCreate)
			if len(input.properties) == 0 {
				continue
			}
			into := schemas.Actions
			if action.Kind == bind.ActionBulk {
				into = schemas.BulkActions
			}
			into[action.Schema.Name] = input.document()
		}
	}

	return schemas, nil
}

func forEveryone(adjustments []bind.Adjustment) []bind.Adjustment {
	adjustments = slices.Clone(adjustments)
	for i := range adjustments {
		adjustments[i].VisibleFor = nil
	}

	return adjustments
}

func (r *resource) componentAbilities() []development.ComponentAbility {
	abilities := inputAbilities("", r.resolved.inputs)
	for _, column := range r.resolved.declared.Table.Columns {
		var name string
		if json.Unmarshal(column.Props["name"], &name) == nil {
			abilities = append(abilities, abilitiesOf("column", name, "visible", r.resolved.list.VisibleFor[name])...)
		}
	}
	for _, filter := range r.resolved.list.Filters {
		abilities = append(abilities, abilitiesOf("filter", filter.Name, "visible", filter.VisibleFor)...)
	}
	for _, tab := range r.resolved.list.Tabs {
		abilities = append(abilities, abilitiesOf("tab", tab.Name, "visible", tab.VisibleFor)...)
	}
	for _, lens := range r.lenses {
		if lens.visibleFor != nil && lens.visibleFor.Name != "" {
			abilities = append(abilities, development.ComponentAbility{Component: "lens", Name: lens.name, Decides: "visible", Method: lens.visibleFor.Name})
		}
	}
	if r.resolved.entries.infolist != nil {
		for _, entry := range r.resolved.entries.infolist.Entries {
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
	// A plain function has no name to give.
	for _, check := range ability.Checks {
		if check.Name != "" {
			abilities = append(abilities, development.ComponentAbility{Component: component, Name: name, Decides: decides, Method: check.Name})
		}
	}

	return abilities
}
