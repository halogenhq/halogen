package halogen

import (
	"context"
	"net/http"

	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/pagination"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func reloadKey(r *web.Request, list *bind.Table) string {
	if !deref(list.Schema.InfiniteScroll) || r.Header.Get("X-Inertia-Partial-Data") == "" {
		return ""
	}
	values := r.URL.Query()["row"]
	if len(values) == 0 {
		return ""
	}
	return values[len(values)-1]
}

func listQuery(r *web.Request, list *bind.Table) schema.TableQuery {
	query := bind.ParseQuery(r.URL.RawQuery, list)
	if reloadKey(r, list) != "" {
		query.Cursor = nil
	}
	return query
}

func rowQuery(r *web.Request, list *bind.Table, query schema.TableQuery) schema.TableQuery {
	if reloadKey(r, list) != "" {
		// The edit may have moved the record out of the open tab.
		query.Search, query.SearchColumns, query.Filters = nil, nil, nil
	}
	return query
}

func (r *Resource[M, U]) cursorPage(req *web.Request, builder *model.Builder[M], page pagination.Page, query schema.TableQuery) (*pagination.CursorPaginator[M], error) {
	if key := reloadKey(req, &r.list); key != "" {
		page.Cursor = pagination.Cursor{}
		record, err := builder.FromRouteBy(routeValue{req, key}, "record", r.routeKey)
		var items []M
		if err == nil {
			items = []M{record}
		} else if web.StatusOf(err) != http.StatusNotFound {
			return nil, err
		}
		return pagination.NewCursor(items, page, pagination.Cursor{}, pagination.Cursor{}), nil
	}
	page.Cursor, _ = pagination.ParseCursor(deref(query.Cursor))
	return builder.CursorPaginate(req, page)
}

type scrollPage struct {
	*schema.CursorPaginator
	metadata pagination.ScrollMetadata
}

// ScrollMetadata gives Inertia the cursors around the projected records.
func (p scrollPage) ScrollMetadata() pagination.ScrollMetadata {
	return p.metadata
}

var rowProps = []string{"can", "recordUrls", "recordActions", "bulkActions", "recordVersions", "groups"}

func scrollProps(resource schema.Resource, rows func() (indexRows, error), props inertia.Props) {
	if !deref(resource.Table.InfiniteScroll) {
		return
	}
	props["records"] = inertia.Scroll(func(context.Context) (any, error) {
		page, err := rows()
		if err != nil {
			return nil, err
		}
		return scrollPage{page.listing.Records.Cursor, page.listing.scroll}, nil
	}).MatchOn("data." + resource.RecordRouteKeyName)
	if _, exists := props["recordUrls"]; !exists {
		props["recordUrls"] = inertia.Lazy(func(context.Context) (schema.RecordURLs, error) { return nil, nil })
	}
	for _, name := range rowProps {
		if prop, ok := props[name].(*inertia.Prop); ok {
			prop.Merge()
		}
	}
}
