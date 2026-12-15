package halogen

import (
	"context"
	"fmt"
	"maps"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

type readOnlyTables interface {
	isTableReadOnly(ctx context.Context) (bool, error)
}

func (r *Resource[M, U]) isTableReadOnly(ctx context.Context) (bool, error) {
	if r.list.ReadOnlyFor == nil {
		return false, nil
	}

	return r.list.ReadOnlyFor(ctx)
}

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

type tableRun int

const (
	runRecord tableRun = iota
	// The toolbar's or a page's header's.
	runNoRecord
	// A bulk action's, or a cell's write, which only the table offers.
	runSelection
)

// A header of a page besides the table may still offer the action to a user whose table is read-only.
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

func (pg *resourcePages[U]) refusingReadOnly(action string, handler web.Handler) web.Handler {
	return func(r *web.Request) *web.Response {
		if err := pg.refuseReadOnly(r, action, runNoRecord); err != nil {
			return web.Fail(err)
		}

		return handler(r)
	}
}
