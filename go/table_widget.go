package halogen

import (
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// narrowedIndex is a resource whose list reads a narrowed query and a
// first page of a size of its own, as a table widget reads it.
type narrowedIndex interface {
	indexNarrowed(req *web.Request, query schema.TableQuery, narrow func(query any) any, limit int) (recordList, error)
}

// tableData returns the table of the records of model's resource in the
// panel that r's query string asks for, from defaults where it asks for
// nothing: the resource's schema with the columns that defaults keep and no
// toolbar or header actions, its record actions only when defaults offer
// them, a page of its records with what the user may do to each, and the
// query that read them. r is the request with the table's own query
// string, as namespaced gives it. A model without a resource in the panel
// is a 404, and a resource that doesn't let the user list its records a
// 403.
func (p *Panel[U]) tableData(r *web.Request, model reflect.Type, defaults bind.TableDefaults) (schema.TableWidgetData, error) {
	resource, ok := p.resourceOf(model)
	if !ok {
		return schema.TableWidgetData{}, &web.Error{Status: http.StatusNotFound}
	}
	if err := resource.authorizeViewAny(r); err != nil {
		return schema.TableWidgetData{}, err
	}
	declared, err := resource.declaredFor(r)
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	declared.Table.ToolbarActions = []schema.ActionItem{}
	declared.Table.HeaderActions = []schema.ActionItem{}
	if !defaults.RecordActions {
		declared.Table.RecordActions = []schema.ActionItem{}
	}
	if defaults.Columns != nil {
		declared.Table.Columns = keepColumns(declared.Table.Columns, defaults.Columns)
	}
	asked, _ := url.ParseQuery(r.URL.RawQuery)
	query := resource.tableQuery(r)
	if defaults.Tab != "" && !asked.Has("tab") {
		query = resource.tableQuery(withTab(r, defaults.Tab))
	}
	if defaults.Sort != nil && asked.Get("sort") == "" {
		query.Sort = []schema.SortLevel{*defaults.Sort}
	}
	if defaults.PerPage > 0 {
		if err := checkPerPage(defaults.PerPage, declared.Table.PaginationPageOptions, resource.Labels().Slug); err != nil {
			return schema.TableWidgetData{}, err
		}
		if asked.Get("per_page") == "" {
			query.PerPage = new(int64(defaults.PerPage))
		}
	}
	maps.Copy(query.Filters, unaskedFilters(defaults.Filters, r.URL.RawQuery))
	limit := 0
	if defaults.WithoutPagination {
		limit = defaults.Limit
		if limit == 0 {
			limit = int(*query.PerPage)
		}
	}
	var listing recordList
	switch narrowed, ok := resource.(narrowedIndex); {
	case ok:
		listing, err = narrowed.indexNarrowed(r, query, defaults.Narrow, limit)
	case defaults.Narrow == nil && limit == 0:
		listing, err = resource.listRecords(r, query)
	default:
		err = fmt.Errorf("halogen: the %s resource's list reads no narrowed query or limit, which its table widget sets", resource.Labels().Slug)
	}
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	// The related resource is the panel's, of its users.
	pg := &resourcePages[U]{panel: p, resource: resource.(resourceFor[U])}
	data := schema.TableWidgetData{
		Resource:      declared,
		Records:       listing.Records,
		Can:           schema.RecordAbilities{},
		RecordActions: schema.RecordActionStates{},
		Query:         query,
		Paginated:     !defaults.WithoutPagination,
	}
	for _, row := range listing.Rows {
		key, err := resource.routeKeyOf(row)
		if err != nil {
			return schema.TableWidgetData{}, err
		}
		if data.Can[key], err = pg.abilities(r, row); err != nil {
			return schema.TableWidgetData{}, err
		}
		if !defaults.RecordActions {
			continue
		}
		if data.RecordActions[key], err = pg.actionStates(r, pg.placed(placeRecord), row); err != nil {
			return schema.TableWidgetData{}, err
		}
	}
	if err := pg.imageURLs(r, &data.Records, data.Can); err != nil {
		return schema.TableWidgetData{}, err
	}

	return data, nil
}

// checkPerPage fails unless options, the page sizes of the table of the
// resource slug, offer perPage, a table widget's own, which the table would
// otherwise replace with its default size, unnoticed.
func checkPerPage(perPage int, options []int64, slug string) error {
	if slices.Contains(options, int64(perPage)) {
		return nil
	}

	return fmt.Errorf("halogen: TableWidget.PerPage(%d) isn't a page size of the %s table, which offers %v: offer it with the table's Paginated, or choose one of those", perPage, slug, options)
}

// keepColumns returns the columns that names name, in names' order.
func keepColumns(columns []schema.Column, names []string) []schema.Column {
	kept := []schema.Column{}
	for _, name := range names {
		index := slices.IndexFunc(columns, func(column schema.Column) bool {
			var named string
			return json.Unmarshal(column.Props["name"], &named) == nil && named == name
		})
		if index >= 0 {
			kept = append(kept, columns[index])
		}
	}

	return kept
}

// withTab returns r with tab=name in its query string, as a click on the
// table's tab sends it, whose list opens that tab if the table has it.
func withTab(r *web.Request, name string) *web.Request {
	inner := r.Clone(r.Context())
	inner.URL.RawQuery = strings.TrimPrefix(inner.URL.RawQuery+"&tab="+url.QueryEscape(name), "&")

	return r.WithHTTP(inner)
}

// unaskedFilters returns filters, unless rawQuery, a table's own query
// string, sets any of the table's filters.
func unaskedFilters(filters map[string]schema.FilterValue, rawQuery string) map[string]schema.FilterValue {
	for pair := range strings.SplitSeq(rawQuery, "&") {
		escaped, _, _ := strings.Cut(pair, "=")
		if key, err := url.QueryUnescape(escaped); err == nil && strings.HasPrefix(key, "filter[") {
			return nil
		}
	}

	return filters
}

// indexNarrowed returns the page of records that query asks for, as Index
// does, among those that narrow keeps, a func over a *model.Builder[M], or
// every one for nil. With a limit, it returns the first limit records
// alone, as a page without a pager.
func (r *Resource[M, U]) indexNarrowed(req *web.Request, query schema.TableQuery, narrow func(query any) any, limit int) (recordList, error) {
	scoped := r.scoped(req)
	if narrow != nil {
		narrowed, ok := narrow(scoped).(*model.Builder[M])
		if !ok {
			return recordList{}, fmt.Errorf("halogen: the %s resource's table was narrowed to another model's query", r.labels.Slug)
		}
		scoped = narrowed
	}

	return r.index(req, scoped, query, limit)
}
