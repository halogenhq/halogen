package halogen

import (
	"context"
	"encoding/json/v2"
	"maps"
	"net/http"
	"net/url"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func choicesToCheck(ctx context.Context, fields, validated []bind.Input) []bind.Input {
	// A cell can invalidate an unchanged choice that depends on it.
	if savesSection(ctx) {
		return fields
	}
	return validated
}

func writesChoice(column bind.Editable, input bind.Input) bool {
	return column.Relationship == nil || column.Relationship.Model == input.Related
}

func columnRedirect(r *web.Request, column bind.Editable) *web.Response {
	if column.InfiniteScroll {
		return web.Back().WithQuery(url.Values{"row": {r.PathValue("record")}})
	}
	return web.Back()
}

func (pg *resourcePages[U]) columnOptions(r *web.Request) *web.Response {
	if err := pg.resource.AuthorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	cells, ok := pg.resource.(cellWrites)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	name := r.PathValue("column")
	col, ok, err := cells.editableColumn(r, name)
	if err != nil {
		return web.Fail(err)
	}
	if !ok || col.Relationship == nil {
		return web.Abort(http.StatusNotFound)
	}
	access, err := bind.ResolveAccess(r, cells.formInputs())
	if err != nil {
		return web.Fail(err)
	}
	if access.IsLocked(name) {
		return web.Abort(http.StatusForbidden)
	}
	related, err := pg.related(r, col.Relationship.Model)
	if err != nil {
		return web.Fail(err)
	}
	page, err := col.Relationship.Page(r, related.(scopedResource).scopedQuery(r), optionsQuery(r).Search, r.Page(optionsLimit))
	if err != nil {
		return web.Fail(err)
	}
	return web.JSON(page)
}

func (r *Resource[M, U]) cellRelationships(ctx context.Context) (map[string]bind.Editable, error) {
	if len(r.list.Editable) == 0 {
		return nil, nil
	}
	table, _, err := r.list.For(ctx)
	if err != nil {
		return nil, err
	}
	return table.Editable, nil
}

func (pg *resourcePages[U]) labelCells(r *web.Request, records schema.Records) error {
	cells, ok := pg.resource.(interface {
		cellRelationships(context.Context) (map[string]bind.Editable, error)
	})
	if !ok {
		return nil
	}
	columns, err := cells.cellRelationships(r)
	if err != nil {
		return err
	}
	var rows []schema.ResourceRecord
	switch {
	case records.Paginator != nil:
		rows = records.Paginator.Data
	case records.Simple != nil:
		rows = records.Simple.Data
	case records.Cursor != nil:
		rows = records.Cursor.Data
	}
	for name, col := range columns {
		rel := col.Relationship
		if rel == nil {
			continue
		}
		related, ok := pg.panel.resourceOf(rel.Model)
		if !ok {
			continue
		}
		allowed, err := isAllowed(related.AuthorizeViewAny(r))
		if err != nil {
			return err
		}
		if !allowed {
			continue
		}
		keys := map[string]bool{}
		for _, row := range rows {
			if key := queryText(row[name]); key != "" {
				keys[key] = true
			}
		}
		if len(keys) == 0 {
			continue
		}
		options, err := rel.Labels(r, related.scopedQuery(r), slices.Collect(maps.Keys(keys)))
		if err != nil {
			return err
		}
		labels := map[string]string{}
		for _, option := range options {
			labels[option.Value] = option.Label
		}
		for _, row := range rows {
			label, ok := labels[queryText(row[name])]
			if !ok {
				continue
			}
			states := map[string]schema.CellState{}
			if raw := row[schema.CellStates]; len(raw) > 0 {
				if err := json.Unmarshal(raw, &states); err != nil {
					return err
				}
			}
			state := states[name]
			state.Label = &label
			states[name] = state
			row[schema.CellStates], err = json.Marshal(states)
			if err != nil {
				return err
			}
		}
	}
	return nil
}

func hasEditableCells(table schema.Table) bool {
	for _, column := range table.Columns {
		switch column.Component {
		case "SelectColumn", "ToggleColumn", "CheckboxColumn", "TextInputColumn":
			return true
		}
	}
	return false
}
