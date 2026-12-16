package halogen

import (
	"context"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

type groupedReads interface {
	recordGroups(ctx context.Context, query schema.TableQuery, rows []any) (schema.Nullable[[]schema.RecordGroup], error)
	expansion(ctx context.Context, key string) (schema.EntryStates, error)
}

func (r *Resource[M, U]) recordGroups(ctx context.Context, query schema.TableQuery, rows []any) (schema.Nullable[[]schema.RecordGroup], error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return schema.Nullable[[]schema.RecordGroup]{}, err
	}
	list := table.list
	group, ok := list.OpenGroup(query)
	if !ok {
		return schema.Null[[]schema.RecordGroup](), nil
	}
	records := make([]schema.ResourceRecord, len(rows))
	for i, row := range rows {
		record, err := wireRecord(row)
		if err != nil {
			return schema.Nullable[[]schema.RecordGroup]{}, err
		}
		records[i] = record
	}

	groups := group.RecordGroups(ctx, records)
	if !group.Date && len(groups) > 0 && len(list.Summaries) > 0 {
		if err := r.summarizeGroups(ctx, list, query, group.Column, rows, groups); err != nil {
			return schema.Nullable[[]schema.RecordGroup]{}, err
		}
	}
	return schema.NewNullable(groups), nil
}

func (r *Resource[M, U]) expansion(ctx context.Context, key string) (schema.EntryStates, error) {
	if r.list.Expansion == nil {
		return schema.EntryStates{}, web.Errorf(http.StatusNotFound, "")
	}
	record, err := r.find(ctx, key)
	if err != nil {
		return schema.EntryStates{}, err
	}
	states, err := modalContent(ctx, r.list.Expansion, record)
	if err != nil {
		return schema.EntryStates{}, err
	}

	return *states, nil
}

func (pg *resourcePages[U]) expansion(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	reads, ok := pg.resource.(groupedReads)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	states, err := reads.expansion(r, r.PathValue("record"))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(states).WithHeader("Cache-Control", "no-store")
}

func (pg *resourcePages[U]) listProps(query schema.TableQuery, read func() (indexRows, error), page *pages.ResourcesIndex, lazyLoaded bool) {
	reads, ok := pg.resource.(groupedReads)
	if !ok {
		return
	}
	page.Groups = loadedAfterPage(lazyLoaded, func(ctx context.Context) (schema.Nullable[[]schema.RecordGroup], error) {
		rows, err := read()
		if err != nil {
			return schema.Nullable[[]schema.RecordGroup]{}, err
		}
		return reads.recordGroups(ctx, query, rows.listing.Rows)
	})
}
