package halogen

import (
	"context"
	"net/http"

	"go.laravel.com/crypt"
	"go.laravel.com/inertia"
	"go.laravel.com/pagination"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

func reloadKey(r *web.Request, list *bind.Table) string {
	if !optional.Value(list.Schema.InfiniteScroll) || r.Header.Get("X-Inertia-Partial-Data") == "" {
		return ""
	}
	values := r.URL.Query()["row"]
	if len(values) == 0 {
		return ""
	}
	return values[len(values)-1]
}

func listQuery(r *web.Request, list *bind.Table) schema.TableQuery {
	query := queryOf(r, r.URL.RawQuery, list)
	if reloadKey(r, list) != "" {
		query.Cursor = nil
	}
	return query
}

// A table with translated columns shows them in the page's content locale.
func queryOf(ctx context.Context, queryString string, list *bind.Table) schema.TableQuery {
	query := bind.ParseQuery(queryString, list)
	if list.ShowsTranslations(ctx) {
		query.Locale = bind.ShownContentLocale(ctx)
	}
	if query.Layout == schema.ListLayoutCalendar {
		list.Calendar.Shown(ctx, &query)
	}
	if query.Layout == schema.ListLayoutPlanner {
		list.Planner.Shown(ctx, &query)
	}
	return query
}

func rowQuery(r *web.Request, list *bind.Table, query schema.TableQuery) schema.TableQuery {
	if reloadKey(r, list) != "" {
		// The edit may have moved the record out of the open tab.
		query.Search, query.SearchColumns, query.Filters, query.Tab = nil, nil, nil, nil
	}
	return query
}

func (r *resource) cursorPage(req *web.Request, listing bind.Listing, page pagination.Page, query schema.TableQuery) (*pagination.CursorPaginator[any], error) {
	if key := reloadKey(req, &r.resolved.list); key != "" {
		page.Cursor = pagination.Cursor{}
		record, err := listing.Matching().FromRouteBy(req, key, r.resolved.routeKey)
		var items []any
		if err == nil {
			items = []any{record}
		} else if web.StatusOf(err) != http.StatusNotFound {
			return nil, err
		}
		return pagination.NewCursor(items, page, pagination.Cursor{}, pagination.Cursor{}), nil
	}
	requested, cursor := r.openCursor(req, optional.Value(query.Cursor))
	page.Cursor = cursor
	found, err := listing.CursorPage(req, page)
	if err != nil {
		return nil, err
	}
	previous, err := r.sealCursor(req, found.PreviousCursor())
	if err != nil {
		return nil, err
	}
	next, err := r.sealCursor(req, found.NextCursor())
	if err != nil {
		return nil, err
	}
	page.Cursor = requested

	return pagination.NewCursor(found.Items(), page, previous, next), nil
}

// A pageCursor is a list's cursor as it travels: sealed, for the list that gave it. The framework's own tells the values
// that its record's order compares, which a list may mask or never show, and reads the records around any others that a
// request writes in one.
type pageCursor struct {
	Panel    string
	Resource string
	Cursor   string
}

const sealedCursor = "sealed"

func (r *resource) sealCursor(ctx context.Context, cursor pagination.Cursor) (pagination.Cursor, error) {
	if cursor.IsZero() {
		return cursor, nil
	}
	sealed, err := crypt.Encrypt(ctx, pageCursor{Panel: panelOf(ctx), Resource: r.labels.Slug, Cursor: cursor.String()})
	if err != nil {
		return pagination.Cursor{}, err
	}

	return pagination.Cursor{Values: map[string]any{sealedCursor: sealed}}, nil
}

// openCursor returns the cursor that text seals, with the one that it holds. Text that isn't a cursor of this list
// reads as its first page.
func (r *resource) openCursor(ctx context.Context, text string) (requested, opened pagination.Cursor) {
	requested, _ = pagination.ParseCursor(text)
	sealed, _ := requested.Values[sealedCursor].(string)
	held, err := crypt.Decrypt[pageCursor](ctx, sealed)
	if err != nil || held.Panel != panelOf(ctx) || held.Resource != r.labels.Slug {
		return pagination.Cursor{}, pagination.Cursor{}
	}
	opened, _ = pagination.ParseCursor(held.Cursor)

	return requested, opened
}

type scrollPage struct {
	*schema.CursorPaginator
	metadata pagination.ScrollMetadata
}

// ScrollMetadata gives Inertia the cursors around the projected records.
func (p scrollPage) ScrollMetadata() pagination.ScrollMetadata {
	return p.metadata
}

func rowProps(page *pages.ResourcesIndex) []*inertia.Prop {
	var props []*inertia.Prop
	for _, prop := range []*inertia.Prop{page.Can, page.RecordURLs, page.RecordActions, page.BulkActions, page.RecordVersions, page.RecordParents, page.RecordIconNodes, page.Groups} {
		if prop != nil {
			props = append(props, prop)
		}
	}

	return props
}

func scrollProps(table schema.Table, keyName string, rows func() (indexRows, error), page *pages.ResourcesIndex) {
	if !optional.Value(table.InfiniteScroll) {
		return
	}
	page.Records = inertia.Scroll(func(context.Context) (any, error) {
		read, err := rows()
		if err != nil {
			return nil, err
		}
		return scrollPage{read.listing.Records.Cursor, read.listing.scroll}, nil
	}).MatchOn("data." + keyName)
	if page.RecordURLs == nil {
		page.RecordURLs = inertia.Lazy(func(context.Context) (schema.RecordURLs, error) { return nil, nil })
	}
	for _, prop := range rowProps(page) {
		prop.Merge()
	}
}
