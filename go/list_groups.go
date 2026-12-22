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

func (r *resource) expansion(ctx context.Context, key string) (schema.EntryStates, error) {
	if r.resolved.list.Expansion == nil {
		return schema.EntryStates{}, web.Errorf(http.StatusNotFound, "")
	}
	record, err := r.find(ctx, key)
	if err != nil {
		return schema.EntryStates{}, err
	}
	states, err := modalContent(ctx, r.resolved.list.Expansion, record)
	if err != nil {
		return schema.EntryStates{}, err
	}

	return *states, nil
}

func (pg *resourcePages) expansion(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	states, err := pg.resource.expansion(r, r.PathValue("record"))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(states).WithHeader("Cache-Control", "no-store")
}

func (pg *resourcePages) listProps(query schema.TableQuery, read func() (indexRows, error), page *pages.ResourcesIndex, lazyLoaded bool) {
	page.Groups = loadedAfterPage(lazyLoaded, func(ctx context.Context) (schema.Nullable[[]schema.RecordGroup], error) {
		rows, err := read()
		if err != nil {
			return schema.Nullable[[]schema.RecordGroup]{}, err
		}
		return pg.resource.recordGroups(ctx, query, rows.listing.Rows)
	})
	page.BoardColumns = loadedAfterPage(lazyLoaded, func(context.Context) (schema.Nullable[[]schema.BoardColumnRecords], error) {
		rows, err := read()
		if err != nil || rows.listing.BoardColumns == nil {
			return schema.Nullable[[]schema.BoardColumnRecords]{}, err
		}
		return schema.NewNullable(rows.listing.BoardColumns), nil
	})
}
