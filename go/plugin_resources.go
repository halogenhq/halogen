package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// ResourceAdditions is what a panel's ResourcesFunc adds to one of its
// resources: actions of package action's panel-wide kinds, such as
// action.NewPanelRecordAction, columns and filters of its own, and its opening
// to AI.
type ResourceAdditions[U auth.Authenticatable] struct {
	engine *resourceAdditions
}

type resourceAdditions struct {
	actions [places][]action.Item
	columns []*panelColumn
	filters []*panelFilter
	// Set by the host's ResourcesFunc alone.
	openToAI bool
}

// OpenToAI opens the resource to AI, the panel's assistant and the clients of
// its MCP server: what its own AI declares, a plugin's offer of writes among
// it, or its reads when it declares none. A resource whose AI returns
// ai.NewAccess() stays closed. Only the host opens a resource: the panel fails
// to boot when a plugin's ResourcesFunc calls OpenToAI.
//
//	panel.ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
//		return additions.OpenToAI()
//	})
func (a *ResourceAdditions[U]) OpenToAI() *ResourceAdditions[U] {
	a.engine.openToAI = true

	return a
}

// AddHeaderAction adds an action to the list's header, an
// action.NewPanelResourceAction.
func (a *ResourceAdditions[U]) AddHeaderAction(item action.Item) *ResourceAdditions[U] {
	a.engine.actions[placeIndexHeader] = append(a.engine.actions[placeIndexHeader], item)

	return a
}

// AddRecordAction adds an action to each row of the list, an
// action.NewPanelRecordAction.
func (a *ResourceAdditions[U]) AddRecordAction(item action.Item) *ResourceAdditions[U] {
	a.engine.actions[placeRecord] = append(a.engine.actions[placeRecord], item)

	return a
}

// AddRecordHeaderAction adds an action to the headers of the record's View
// and edit pages, an action.NewPanelRecordAction.
func (a *ResourceAdditions[U]) AddRecordHeaderAction(item action.Item) *ResourceAdditions[U] {
	a.engine.actions[placeViewHeader] = append(a.engine.actions[placeViewHeader], item)
	a.engine.actions[placeEditHeader] = append(a.engine.actions[placeEditHeader], item)

	return a
}

// AddBulkAction adds an action to the list's toolbar, an
// action.NewPanelBulkAction.
func (a *ResourceAdditions[U]) AddBulkAction(item action.Item) *ResourceAdditions[U] {
	a.engine.actions[placeToolbar] = append(a.engine.actions[placeToolbar], item)

	return a
}

// AddColumn adds column to the list's table, after the resource's own
// columns.
func (a *ResourceAdditions[U]) AddColumn(column *PanelColumn[U]) *ResourceAdditions[U] {
	a.engine.columns = append(a.engine.columns, column.engine)

	return a
}

// AddFilter adds filter to the list's filters, after the resource's own
// filters.
func (a *ResourceAdditions[U]) AddFilter(filter *PanelFilter[U]) *ResourceAdditions[U] {
	a.engine.filters = append(a.engine.filters, filter.engine)

	return a
}

// PanelColumn is a column that a panel adds to every resource's list, whose
// values it computes for each page of records by their route keys, such as
// a plugin's pins. It sorts and searches nothing, and a resource's exports
// leave it out.
type PanelColumn[U auth.Authenticatable] struct {
	engine *panelColumn
}

type panelColumn struct {
	name            string
	label           string
	labelKey        *i18n.Label
	placeholder     *i18n.Label
	toggleable      bool
	hiddenByDefault bool
	values          func(ctx context.Context, slug string, keys []string) (map[string]any, error)
}

// NewPanelColumn returns the column name, whose values values returns for
// the records of the resource slug whose route keys are keys, by key, as
// user sees them, nil for a guest:
//
//	halogen.NewPanelColumn("pinned", func(ctx context.Context, slug string, keys []string, user *models.User) (map[string]any, error) {
//		return pins.For(ctx, user, slug, keys)
//	})
func NewPanelColumn[U auth.Authenticatable](name string, values func(ctx context.Context, slug string, keys []string, user *U) (map[string]any, error)) *PanelColumn[U] {
	return &PanelColumn[U]{&panelColumn{name: name, values: func(ctx context.Context, slug string, keys []string) (map[string]any, error) {
		return values(ctx, slug, keys, auth.User[U](ctx))
	}}}
}

// Label sets the column's header in place of the one its name gives.
func (c *PanelColumn[U]) Label[T i18n.Words](label T) *PanelColumn[U] {
	c.engine.label, c.engine.labelKey = messages.WordsOf(label)

	return c
}

// Placeholder shows text, in the cell of a record without a value.
func (c *PanelColumn[U]) Placeholder[T i18n.Words](text T) *PanelColumn[U] {
	c.engine.placeholder = new(i18n.LabelOf(text))

	return c
}

// Toggleable lets the user hide the column.
func (c *PanelColumn[U]) Toggleable() *PanelColumn[U] {
	c.engine.toggleable = true

	return c
}

// ToggleableHiddenByDefault lets the user show the column, which the list
// hides until they do.
func (c *PanelColumn[U]) ToggleableHiddenByDefault() *PanelColumn[U] {
	c.engine.toggleable, c.engine.hiddenByDefault = true, true

	return c
}

func (c *panelColumn) schema(ctx context.Context) (schema.Column, error) {
	label := c.label
	if c.labelKey != nil {
		label = c.labelKey.Message(ctx)
	}
	if label == "" {
		label = i18n.AttributeLabel(c.name).Message(ctx)
	}
	column := schema.TextColumn{ColumnBase: schema.ColumnBase{Name: c.name, Label: label, Toggleable: c.toggleable}}
	if c.placeholder != nil {
		column.Placeholder = new(c.placeholder.Message(ctx))
	}
	if c.hiddenByDefault {
		column.ToggledHiddenByDefault = new(true)
	}

	return schema.ColumnOf(schema.BuiltinColumn{TextColumn: &column})
}

// ResourcesFunc adds to each of the panel's resources, its plugins' among
// them, what add returns, as Filament's plugins reach every resource
// through configureUsing: actions that each resource's policy still decides,
// and columns and filters of the panel's own. It runs once for each resource
// as the panel checks its configuration:
//
//	panel.ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
//		return additions.AddRecordAction(action.NewPanelRecordAction(Pin{})).AddColumn(pinned)
//	})
//
// The panel fails to boot when an added action, column or filter takes a
// name that the resource's own actions, columns or filters use.
func (p *Panel[U]) ResourcesFunc(add func(resource PanelResource[U], additions *ResourceAdditions[U]) *ResourceAdditions[U]) *Panel[U] {
	var plugin string
	if by := p.engine.checks.plugin; by != nil {
		plugin = by.id
	}
	p.engine.resourcesFuncs = append(p.engine.resourcesFuncs, resourcesFunc{plugin, func(resource any, additions *resourceAdditions) *resourceAdditions {
		return add(resource.(PanelResource[U]), &ResourceAdditions[U]{additions}).engine
	}})

	return p
}

type resourcesFunc struct {
	// The ID of the plugin that added it, or empty for the host's.
	plugin string
	add    func(resource any, additions *resourceAdditions) *resourceAdditions
}

type boundAdditions struct {
	actions [places][]bind.ActionItem
	columns []*panelColumn
	filters []*panelFilter
	// The list with the filters after its own, for one resource or lens, or nil without filters.
	list *bind.Table
}

func (p *panel) bindAdditions(booted map[*resource]bool) []error {
	p.additions, p.ai.exposures = map[*resource]*boundAdditions{}, map[*resource]bind.Exposure{}
	var problems []error
	opening := map[string]bool{}
	for i, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		additions, opened := &resourceAdditions{}, false
		for _, by := range p.resourcesFuncs {
			additions.openToAI = false
			additions = by.add(p.declared[i], additions)
			switch {
			case additions.openToAI && by.plugin == "":
				opened = true
			case additions.openToAI && !opening[by.plugin]:
				opening[by.plugin] = true
				problems = append(problems, fmt.Errorf("halogen: the %s panel: the %s plugin: its ResourcesFunc calls OpenToAI, which only the host may, since it opens the panel's records to AI: drop it from the plugin, and let its docs ask the host to call it", p.id, by.plugin))
			}
		}
		offered := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i) != ""
		if err := errors.Join(p.openToAI(resource, opened, offered)...); err != nil {
			problems = append(problems, callsite.Within(fmt.Sprintf("halogen: the %s panel's ResourcesFunc on its %s resource", p.id, resource.Labels().Slug), err))
		}
		if len(p.resourcesFuncs) == 0 || resource.isNested() {
			continue
		}
		bound, err := p.bindAddition(resource, additions)
		for _, list := range resource.everyList() {
			if err == nil {
				p.additions[list], err = bound.over(list)
			}
		}
		if err != nil {
			problems = append(problems, callsite.Within(fmt.Sprintf("halogen: the %s panel's ResourcesFunc on its %s resource", p.id, resource.Labels().Slug), err))
		}
	}

	return problems
}

func (p *panel) bindAddition(resource *resource, additions *resourceAdditions) (*boundAdditions, error) {
	target := bind.ActionTarget{User: p.users.Type(), Resource: &bind.PanelResource{Slug: resource.Labels().Slug, RouteKey: resource.routeKeyOf}}
	ownActions, ownColumns, ownFilters := ownNames(resource)
	bound := &boundAdditions{columns: additions.columns, filters: additions.filters}
	var problems []error
	for place := range places {
		seen := map[string]bool{}
		for _, item := range additions.actions[place] {
			added, err := item.BindAction(target)
			if err != nil {
				problems = append(problems, err)
				continue
			}
			for _, action := range bind.Actions([]bind.ActionItem{added}) {
				name := action.Schema.Name
				if action.Ability == "" {
					problems = append(problems, fmt.Errorf("the %s action isn't one of a panel's: add an action.NewPanelResourceAction, NewPanelRecordAction or NewPanelBulkAction", name))
				}
				if slices.Contains(ownActions, name) || seen[name] {
					problems = append(problems, fmt.Errorf("it adds the %s action, whose name the resource's own actions or another addition use: give it another with its definition's Name", name))
				}
				seen[name] = true
				authorizeAddition(resource, action)
			}
			bound.actions[place] = append(bound.actions[place], added)
		}
	}
	columns := map[string]bool{}
	for _, column := range additions.columns {
		if slices.Contains(ownColumns, column.name) || columns[column.name] {
			problems = append(problems, fmt.Errorf("it adds the %s column, whose name the resource's own columns or another addition use: give it another", column.name))
		}
		columns[column.name] = true
	}
	filters := map[string]bool{}
	for _, filter := range additions.filters {
		if err := filter.problem(); err != nil {
			problems = append(problems, err)
			continue
		}
		if slices.Contains(ownFilters, filter.name) || filters[filter.name] {
			problems = append(problems, fmt.Errorf("it adds the %s filter, whose name the resource's own filters or another addition use: give it another", filter.name))
		}
		if resource.isStored() {
			problems = append(problems, fmt.Errorf("it adds the %s filter to a resource over a record store, which lists its records itself: a filter that the panel adds narrows a model's query", filter.name))
		}
		filters[filter.name] = true
	}

	return bound, errors.Join(problems...)
}

// over gives list, the resource's or a lens's, the additions, whose filters keep its records by its key.
func (a *boundAdditions) over(list *resource) (*boundAdditions, error) {
	if len(a.filters) == 0 {
		return a, nil
	}
	table := list.resolved.list
	table.Filters, table.Schema.Filters = slices.Clone(table.Filters), slices.Clone(table.Schema.Filters)
	for _, filter := range a.filters {
		shown, bound, err := filter.bind(list)
		if err != nil {
			return nil, err
		}
		table.Filters, table.Schema.Filters = append(table.Filters, bound), append(table.Schema.Filters, shown)
	}
	over := *a
	over.list = &table

	return &over, nil
}

func ownNames(resource *resource) (actions, columns, filters []string) {
	for place := range places {
		for _, action := range bind.Actions(resource.boundActions(place)) {
			actions = append(actions, action.Schema.Name)
		}
	}
	for _, list := range resource.everyList() {
		columns = append(columns, list.columnNames()...)
		for _, filter := range list.resolved.list.Filters {
			filters = append(filters, filter.Name)
		}
	}

	return actions, columns, filters
}

func (r *resource) columnNames() []string {
	var names []string
	for _, column := range r.resolved.list.Schema.Columns {
		var name string
		if json.Unmarshal(column.Props["name"], &name) == nil {
			names = append(names, name)
		}
	}

	return names
}

func authorizeAddition(resource *resource, bound *bind.Action) {
	own, ability := bound.Authorize, bound.Ability
	bound.Authorize = func(ctx context.Context, record any) error {
		var err error
		switch bound.Kind {
		case bind.ActionPage:
			err = authorizeResource(ctx, resource, action.ResourceAbility(ability))
		default:
			err = resource.authorize(ctx, schema.RecordAbility(ability), record)
		}
		if err != nil || own == nil {
			return err
		}

		return own(ctx, record)
	}
}

func authorizeResource(ctx context.Context, resource *resource, ability action.ResourceAbility) error {
	switch ability {
	case action.ResourceAbilityViewAny:
		return resource.authorizeViewAny(ctx)
	case action.ResourceAbilityCreate:
		return resource.authorizeCreate(ctx)
	case action.ResourceAbilityExport:
		return resource.authorizeExport(ctx)
	case action.ResourceAbilityImport:
		return resource.authorizeImport(ctx)
	}

	return auth.DenyAsNotFound()
}

func (p *panel) addedTo(resource *resource) *boundAdditions {
	return p.additions[resource]
}

func additionsOf(ctx context.Context, resource *resource) *boundAdditions {
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		return panel.addedTo(resource)
	}

	return nil
}

func (r *resource) additions(ctx context.Context) (shownAdditions, error) {
	added := additionsOf(ctx, r)
	if added == nil {
		return shownAdditions{}, nil
	}
	var shown shownAdditions
	var err error
	if shown.RecordActions, err = actionSchema(ctx, added.actions[placeRecord]); err != nil {
		return shown, err
	}
	if shown.ToolbarActions, err = actionSchema(ctx, added.actions[placeToolbar]); err != nil {
		return shown, err
	}
	if shown.Columns, err = added.shownColumns(ctx); err != nil {
		return shown, err
	}
	for _, filter := range added.filters {
		described, err := filter.schema(ctx)
		if err != nil {
			return shown, err
		}
		shown.Filters = append(shown.Filters, described)
	}

	return shown, nil
}

func (a *boundAdditions) shownColumns(ctx context.Context) ([]schema.Column, error) {
	if a == nil {
		return nil, nil
	}
	var columns []schema.Column
	for _, column := range a.columns {
		shown, err := column.schema(ctx)
		if err != nil {
			return nil, err
		}
		columns = append(columns, shown)
	}

	return columns, nil
}

func (pg *resourcePages) addedValues(r *web.Request, listing recordList) error {
	added, rows := pg.panel.addedTo(pg.resource), recordRows(listing.Records)
	if added == nil || pg.manager != nil || len(added.columns) == 0 || len(rows) != len(listing.Rows) {
		return nil
	}
	keys := make([]string, len(listing.Rows))
	for i, record := range listing.Rows {
		var err error
		if keys[i], err = pg.resource.routeKeyOf(record); err != nil {
			return err
		}
	}
	slug := pg.resource.Labels().Slug
	for _, column := range added.columns {
		values, err := column.values(r, slug, keys)
		if err != nil {
			return fmt.Errorf("halogen: the %s column of the %s resource: %w", column.name, slug, err)
		}
		for i, key := range keys {
			value, ok := values[key]
			if !ok {
				continue
			}
			encoded, err := json.Marshal(value)
			if err != nil {
				return fmt.Errorf("halogen: the %s column of the %s resource: %w", column.name, slug, err)
			}
			rows[i][column.name] = encoded
		}
	}

	return nil
}

func recordRows(records schema.Records) []schema.ResourceRecord {
	switch {
	case records.Paginator != nil:
		return records.Paginator.Data
	case records.Simple != nil:
		return records.Simple.Data
	case records.Cursor != nil:
		return records.Cursor.Data
	}

	return nil
}
