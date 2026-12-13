package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ResourceAbility is an ability of a resource's policy that takes no
// record, which an action that a panel adds to every resource's header
// needs.
type ResourceAbility string

// The abilities of a resource's policy that take no record.
const (
	ResourceAbilityViewAny ResourceAbility = "view_any"
	ResourceAbilityCreate  ResourceAbility = "create"
	ResourceAbilityExport  ResourceAbility = "export"
	ResourceAbilityImport  ResourceAbility = "import"
)

// ResourceAdditions is what a panel's ResourcesFunc adds to one of its
// resources: actions of package action's panel-wide kinds, such as
// action.NewPanelRecordAction, and columns of its own.
type ResourceAdditions[U auth.Authenticatable] struct {
	actions [places][]ActionItem
	columns []*PanelColumn[U]
}

// AddHeaderAction adds an action to the list's header, an
// action.NewPanelResourceAction.
func (a *ResourceAdditions[U]) AddHeaderAction(item ActionItem) *ResourceAdditions[U] {
	a.actions[placeIndexHeader] = append(a.actions[placeIndexHeader], item)

	return a
}

// AddRecordAction adds an action to each row of the list, an
// action.NewPanelRecordAction.
func (a *ResourceAdditions[U]) AddRecordAction(item ActionItem) *ResourceAdditions[U] {
	a.actions[placeRecord] = append(a.actions[placeRecord], item)

	return a
}

// AddRecordHeaderAction adds an action to the headers of the record's View
// and edit pages, an action.NewPanelRecordAction.
func (a *ResourceAdditions[U]) AddRecordHeaderAction(item ActionItem) *ResourceAdditions[U] {
	a.actions[placeViewHeader] = append(a.actions[placeViewHeader], item)
	a.actions[placeEditHeader] = append(a.actions[placeEditHeader], item)

	return a
}

// AddBulkAction adds an action to the list's toolbar, an
// action.NewPanelBulkAction.
func (a *ResourceAdditions[U]) AddBulkAction(item ActionItem) *ResourceAdditions[U] {
	a.actions[placeToolbar] = append(a.actions[placeToolbar], item)

	return a
}

// AddColumn adds column to the list's table, after the resource's own
// columns.
func (a *ResourceAdditions[U]) AddColumn(column *PanelColumn[U]) *ResourceAdditions[U] {
	a.columns = append(a.columns, column)

	return a
}

// PanelColumn is a column that a panel adds to every resource's list, whose
// values it computes for each page of records by their route keys, such as
// a plugin's pins. It sorts and searches nothing, and a resource's exports
// leave it out.
type PanelColumn[U auth.Authenticatable] struct {
	name            string
	label           string
	labelKey        *i18n.Label
	toggleable      bool
	hiddenByDefault bool
	values          func(ctx context.Context, slug string, keys []string, user *U) (map[string]any, error)
}

// NewPanelColumn returns the column name, whose values values returns for
// the records of the resource slug whose route keys are keys, by key, as
// user sees them, nil for a guest:
//
//	halogen.NewPanelColumn("pinned", func(ctx context.Context, slug string, keys []string, user *models.User) (map[string]any, error) {
//		return pins.For(ctx, user, slug, keys)
//	})
func NewPanelColumn[U auth.Authenticatable](name string, values func(ctx context.Context, slug string, keys []string, user *U) (map[string]any, error)) *PanelColumn[U] {
	return &PanelColumn[U]{name: name, values: values}
}

// Label sets the column's header in place of the one its name gives: words,
// or a catalog's label, which reads in the request's locale.
func (c *PanelColumn[U]) Label[T i18n.Words](label T) *PanelColumn[U] {
	c.label, c.labelKey = wordsOf(label)

	return c
}

// Toggleable lets the user hide the column.
func (c *PanelColumn[U]) Toggleable() *PanelColumn[U] {
	c.toggleable = true

	return c
}

// ToggleableHiddenByDefault lets the user show the column, which the list
// hides until they do.
func (c *PanelColumn[U]) ToggleableHiddenByDefault() *PanelColumn[U] {
	c.toggleable, c.hiddenByDefault = true, true

	return c
}

// schema returns the column as the table shows it in the locale of ctx.
func (c *PanelColumn[U]) schema(ctx context.Context) (schema.Column, error) {
	label := c.label
	if c.labelKey != nil {
		label = c.labelKey.Message(ctx)
	}
	if label == "" {
		label = bind.Field{Column: c.name}.Label()
	}
	column := schema.TextColumn{ColumnBase: schema.ColumnBase{Name: c.name, Label: label, Toggleable: c.toggleable}}
	if c.hiddenByDefault {
		column.ToggledHiddenByDefault = new(true)
	}

	return schema.ColumnOf(schema.BuiltinColumn{TextColumn: &column})
}

// ResourcesFunc adds to each of the panel's resources, its plugins' among
// them, what add returns, as Filament's plugins reach every resource
// through configureUsing: actions that each resource's policy still decides
// and columns of the panel's own. It runs once for each resource as the
// panel checks its configuration:
//
//	panel.ResourcesFunc(func(resource halogen.ResourceIdentity, additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
//		return additions.AddRecordAction(action.NewPanelRecordAction(Pin{})).AddColumn(pinned)
//	})
//
// The panel fails to boot when an added action or column takes a name that
// the resource's own actions or columns use.
func (p *Panel[U]) ResourcesFunc(add func(resource ResourceIdentity, additions *ResourceAdditions[U]) *ResourceAdditions[U]) *Panel[U] {
	p.resourcesFuncs = append(p.resourcesFuncs, add)

	return p
}

// boundAdditions is what the panel added to one of its resources, bound
// over it: the actions in each place, and the columns.
type boundAdditions[U auth.Authenticatable] struct {
	actions [places][]bind.ActionItem
	columns []*PanelColumn[U]
}

// bindAdditions runs the panel's ResourcesFunc for each resource that
// booted and binds what it adds over the resource, with the problems of a
// name that the resource's own actions or columns take.
func (p *Panel[U]) bindAdditions(booted map[AnyResource]bool) []error {
	p.additions = map[AnyResource]*boundAdditions[U]{}
	if len(p.resourcesFuncs) == 0 {
		return nil
	}
	var problems []error
	for _, resource := range p.resources {
		if !booted[resource] || parentOf(resource) != nil {
			continue
		}
		additions := &ResourceAdditions[U]{}
		for _, add := range p.resourcesFuncs {
			additions = add(resource, additions)
		}
		bound, err := p.bindAddition(resource, additions)
		if err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's ResourcesFunc on its %s resource: %w", p.id, resource.Labels().Slug, err))
			continue
		}
		p.additions[resource] = bound
	}

	return problems
}

// bindAddition binds additions over resource.
func (p *Panel[U]) bindAddition(resource AnyResource, additions *ResourceAdditions[U]) (*boundAdditions[U], error) {
	target := bind.ActionTarget{User: reflect.TypeFor[U](), Resource: resource}
	ownActions, ownColumns := ownNames(resource)
	bound := &boundAdditions[U]{columns: additions.columns}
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

	return bound, errors.Join(problems...)
}

// ownNames returns the names of resource's own actions, in every place,
// and of its table's columns.
func ownNames(resource AnyResource) (actions, columns []string) {
	if lists, ok := resource.(actionLists); ok {
		for place := range places {
			for _, action := range bind.Actions(lists.boundActions(place)) {
				actions = append(actions, action.Schema.Name)
			}
		}
	}
	if listed, ok := resource.(interface{ columnNames() []string }); ok {
		columns = listed.columnNames()
	}

	return actions, columns
}

// columnNames returns the names of the resource's table's columns.
func (r *Resource[M, U]) columnNames() []string {
	var names []string
	for _, column := range r.list.Schema.Columns {
		var name string
		if json.Unmarshal(column.Props["name"], &name) == nil {
			names = append(names, name)
		}
	}

	return names
}

// authorizeAddition makes action, which a panel adds to resource, ask the
// resource's policy for its ability before its own Authorize.
func authorizeAddition(resource AnyResource, action *bind.Action) {
	own, ability := action.Authorize, action.Ability
	action.Authorize = func(ctx context.Context, record any) error {
		var err error
		switch action.Kind {
		case bind.ActionPage:
			err = authorizeResource(ctx, resource, ResourceAbility(ability))
		default:
			err = resource.Authorize(ctx, schema.RecordAbility(ability), record)
		}
		if err != nil || own == nil {
			return err
		}

		return own(ctx, record)
	}
}

// authorizeResource returns nil when the user on ctx may do ability with
// resource's records.
func authorizeResource(ctx context.Context, resource AnyResource, ability ResourceAbility) error {
	switch ability {
	case ResourceAbilityViewAny:
		return resource.AuthorizeViewAny(ctx)
	case ResourceAbilityCreate:
		return resource.AuthorizeCreate(ctx)
	case ResourceAbilityExport:
		if moves, ok := resource.(interface{ authorizeExport(context.Context) error }); ok {
			return moves.authorizeExport(ctx)
		}
	case ResourceAbilityImport:
		if moves, ok := resource.(interface{ authorizeImport(context.Context) error }); ok {
			return moves.authorizeImport(ctx)
		}
	}

	return auth.DenyAsNotFound()
}

// addedTo returns what the panel added to resource, nil for nothing.
func (p *Panel[U]) addedTo(resource AnyResource) *boundAdditions[U] {
	return p.additions[resource]
}

// additionsOf returns what the panel of ctx's request added to resource,
// as a resource's schema reads it.
func additionsOf[U auth.Authenticatable](ctx context.Context, resource AnyResource) *boundAdditions[U] {
	if panel, ok := ctx.Value(panelKey{}).(*Panel[U]); ok {
		return panel.addedTo(resource)
	}

	return nil
}

// declareAdditions adds to declared, the resource's schema, the actions and
// columns that the panel of ctx's request adds to it.
func (r *Resource[M, U]) declareAdditions(ctx context.Context, declared *schema.Resource) error {
	added := additionsOf[U](ctx, r)
	if added == nil {
		return nil
	}
	for place, into := range map[actionPlace]*[]schema.ActionItem{placeRecord: &declared.Table.RecordActions, placeToolbar: &declared.Table.ToolbarActions} {
		shown, err := actionSchema(ctx, added.actions[place])
		if err != nil {
			return err
		}
		*into = append(*into, shown...)
	}
	for _, column := range added.columns {
		shown, err := column.schema(ctx)
		if err != nil {
			return err
		}
		declared.Table.Columns = append(declared.Table.Columns, shown)
	}

	return nil
}

// addedValues sets the values of the panel's columns on rows, the records
// of the list's page, by their route keys.
func (pg *resourcePages[U]) addedValues(r *web.Request, rows []schema.ResourceRecord, keys []string) error {
	added := pg.panel.addedTo(pg.resource)
	if added == nil || pg.manager != nil || len(added.columns) == 0 {
		return nil
	}
	slug, user := pg.resource.Labels().Slug, auth.User[U](r)
	for _, column := range added.columns {
		values, err := column.values(r, slug, keys, user)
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

// recordRows returns the rows of records, a list's page.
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
