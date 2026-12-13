package halogen

import (
	"context"
	"fmt"
	"maps"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// readOnlyTables is a resource whose table a user may see read-only.
type readOnlyTables interface {
	isTableReadOnly(ctx context.Context) (bool, error)
}

// isTableReadOnly reports whether the table is read-only for the user on
// ctx, as its ReadOnlyFor decides.
func (r *Resource[M, U]) isTableReadOnly(ctx context.Context) (bool, error) {
	if r.list.ReadOnlyFor == nil {
		return false, nil
	}

	return r.list.ReadOnlyFor(ctx)
}

// readOnly gives table, the list's schema for the user on ctx, what a
// read-only table offers: no record, toolbar or header action, no column
// action, no empty state action and no reorder.
func (r *Resource[M, U]) readOnly(ctx context.Context, table *schema.Table) error {
	readOnly, err := r.isTableReadOnly(ctx)
	if err != nil || !readOnly {
		return err
	}
	table.ReadOnly = new(true)
	table.RecordActions, table.ToolbarActions, table.HeaderActions = []schema.ActionItem{}, []schema.ActionItem{}, []schema.ActionItem{}
	table.EmptyStateActions = nil
	table.Reorderable = nil
	columns := make([]schema.Column, len(table.Columns))
	for i, column := range table.Columns {
		if _, ok := column.Props["action"]; ok {
			column.Props = maps.Clone(column.Props)
			delete(column.Props, "action")
		}
		columns[i] = column
	}
	table.Columns = columns

	return nil
}

// emptyStateActions returns the wire names of the list page's header
// actions that an empty list offers, failing on a type that the page's
// header doesn't offer.
func (r *Resource[M, U]) emptyStateActions() ([]string, []error) {
	var names []string
	var problems []error
	for _, named := range r.list.EmptyStateActions {
		action, ok := findActionOf(r.actions.bound[placeIndexHeader], named)
		if !ok {
			problems = append(problems, fmt.Errorf("its table's empty state offers the %s action, which isn't one of its IndexHeaderActions: add it there", named))
			continue
		}
		names = append(names, action.Schema.Name)
	}

	return names, problems
}

// tableRun is what a run of an action works on, which tells the pages
// besides the table that may offer it.
type tableRun int

const (
	// runRecord is a run on one record, as a row's or a record page's.
	runRecord tableRun = iota
	// runNoRecord is a run on no record, as the toolbar's or a page's
	// header's.
	runNoRecord
	// runSelection is a run on the selected records, a bulk action's, or a
	// cell's write, which only the table offers.
	runSelection
)

// refuseReadOnly refuses with a 403 a run of action when the resource's
// table is read-only for the user and no page besides the table offers the
// action: a record page's header for a record's, any page's header for one
// on no record, and none for a selection's or a cell's.
func (pg *resourcePages[U]) refuseReadOnly(r *web.Request, action string, run tableRun) error {
	tables, ok := pg.resource.(readOnlyTables)
	if !ok || pg.manager != nil {
		return nil
	}
	readOnly, err := tables.isTableReadOnly(r)
	if err != nil || !readOnly {
		return err
	}
	var places []actionPlace
	switch run {
	case runRecord:
		places = []actionPlace{placeEditHeader, placeViewHeader}
	case runNoRecord:
		places = []actionPlace{placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader}
	}
	for _, place := range places {
		if _, ok := findAction(pg.placed(place), action); ok {
			return nil
		}
	}

	return web.Errorf(http.StatusForbidden, "Forbidden")
}

// refusingReadOnly runs handler, which starts the action on no record, unless
// refuseReadOnly refuses it, as an export from a list that is read-only for
// the user and whose pages' headers don't offer it.
func (pg *resourcePages[U]) refusingReadOnly(action string, handler web.Handler) web.Handler {
	return func(r *web.Request) *web.Response {
		if err := pg.refuseReadOnly(r, action, runNoRecord); err != nil {
			return web.Fail(err)
		}

		return handler(r)
	}
}
