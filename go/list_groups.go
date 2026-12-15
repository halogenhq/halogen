package halogen

import (
	"context"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// groupedReads is a resource whose list groups its records and expands its
// rows.
type groupedReads interface {
	recordGroups(ctx context.Context, query schema.TableQuery, rows []any) (schema.Nullable[[]schema.RecordGroup], error)
	expansion(ctx context.Context, key string) (schema.EntryStates, error)
}

// recordGroups returns the groups of rows, a page of the list that query
// asks for, or null for a list that query doesn't group.
func (r *Resource[M, U]) recordGroups(ctx context.Context, query schema.TableQuery, rows []any) (schema.Nullable[[]schema.RecordGroup], error) {
	list, _, err := r.list.For(ctx)
	if err != nil {
		return schema.Nullable[[]schema.RecordGroup]{}, err
	}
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

// expansion returns the states of the entries that the row of the record
// whose route key is key expands to, as the user on ctx may see them, or a
// 404 for a table whose rows don't expand.
func (r *Resource[M, U]) expansion(ctx context.Context, key string) (schema.EntryStates, error) {
	if r.list.Expansion == nil || key == "" {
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

// expansion answers GET {resource}/expansion?record={key} with the states of
// the entries that the row of the record whose route key is record expands
// to, as the row reads them while it expands, for a user or a guest whom the
// list lets in: a 404 for a table whose rows don't expand, or a record
// outside the list's reach. The answer is never cached.
func (pg *resourcePages[U]) expansion(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	reads, ok := pg.resource.(groupedReads)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	states, err := reads.expansion(r, r.URL.Query().Get("record"))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(states).WithHeader("Cache-Control", "no-store")
}

// listProps gives page the list's groups of its page's records, which read
// reads.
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
