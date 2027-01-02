package halogen

import (
	"context"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

func (r *resource) recordGroups(ctx context.Context, query schema.TableQuery, rows []any) (schema.Nullable[[]schema.RecordGroup], error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return schema.Nullable[[]schema.RecordGroup]{}, err
	}
	list := table.list
	group, ok := list.OpenGroup(query)
	if !ok {
		return schema.Null[[]schema.RecordGroup](), nil
	}
	groups, err := group.RecordGroups(ctx, wire.NewWriter(), rows)
	if err != nil {
		return schema.Nullable[[]schema.RecordGroup]{}, err
	}
	if len(groups) > 0 && len(list.Summaries) > 0 {
		summarize := r.summarizeGroups
		if group.Date {
			summarize = r.summarizeDays
		}
		if err := summarize(ctx, list, query, group, rows, groups); err != nil {
			return schema.Nullable[[]schema.RecordGroup]{}, err
		}
	}
	return schema.NewNullable(groups), nil
}

func (pg *resourcePages) expansionOf(r *web.Request, key string) (schema.EntryStates, error) {
	expansion := pg.resource.resolved.list.Expansion
	if expansion == nil {
		return schema.EntryStates{}, web.Errorf(http.StatusNotFound, "")
	}
	record, err := pg.resource.find(r, key)
	if err != nil {
		return schema.EntryStates{}, err
	}
	states, err := pg.resource.modalContent(pg.forViewer(r, record), expansion, record)
	if err != nil {
		return schema.EntryStates{}, err
	}

	return *states, nil
}

func (pg *resourcePages) expansion(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	states, err := pg.expansionOf(r, r.PathValue("record"))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(states).WithHeader("Cache-Control", "no-store")
}

func (pg *resourcePages) listProps(table schema.Table, query schema.TableQuery, read func() (indexRows, error), page *pages.ResourcesIndex, lazyLoaded bool) {
	page.Groups = loadedAfterPage(lazyLoaded, func(ctx context.Context) (schema.Nullable[[]schema.RecordGroup], error) {
		rows, err := read()
		if err != nil {
			return schema.Nullable[[]schema.RecordGroup]{}, err
		}
		return pg.resource.recordGroups(ctx, query, rows.listing.Rows)
	})
	if table.Tree != nil {
		page.RecordParents = loadedAfterPage(lazyLoaded, func(context.Context) (schema.Nullable[schema.RecordParents], error) {
			rows, err := read()
			if err != nil || rows.listing.Parents == nil {
				return schema.Nullable[schema.RecordParents]{}, err
			}
			return schema.NewNullable(rows.listing.Parents), nil
		})
	}
	page.BoardColumns = loadedAfterPage(lazyLoaded, func(context.Context) (schema.Nullable[[]schema.BoardColumnRecords], error) {
		rows, err := read()
		if err != nil || rows.listing.BoardColumns == nil {
			return schema.Nullable[[]schema.BoardColumnRecords]{}, err
		}
		return schema.NewNullable(rows.listing.BoardColumns), nil
	})
	page.PlannerRows = loadedAfterPage(lazyLoaded, func(context.Context) (schema.Nullable[[]schema.PlannerRow], error) {
		rows, err := read()
		if err != nil || rows.listing.PlannerRows == nil {
			return schema.Nullable[[]schema.PlannerRow]{}, err
		}
		return schema.NewNullable(rows.listing.PlannerRows), nil
	})
}
