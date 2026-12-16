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
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

type narrowedIndex interface {
	indexNarrowed(req *web.Request, query schema.TableQuery, narrow func(query any) any, limit int) (recordList, error)
}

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
	pg := (&resourcePages[U]{panel: p, resource: resource.(resourceFor[U])}).reading()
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
	data.Resource.IconNodes = icons.Of(data.Resource)
	data.RecordIconNodes = recordIconNodes(listing.CellIcons, data.RecordActions)

	return data, nil
}

// The table would replace a size that it doesn't offer with its default, unnoticed.
func checkPerPage(perPage int, options []int64, slug string) error {
	if slices.Contains(options, int64(perPage)) {
		return nil
	}

	return fmt.Errorf("halogen: TableWidget.PerPage(%d) isn't a page size of the %s table, which offers %v: offer it with the table's Paginated, or choose one of those", perPage, slug, options)
}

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

func withTab(r *web.Request, name string) *web.Request {
	inner := r.Clone(r.Context())
	inner.URL.RawQuery = strings.TrimPrefix(inner.URL.RawQuery+"&tab="+url.QueryEscape(name), "&")

	return r.WithHTTP(inner)
}

func unaskedFilters(filters map[string]schema.FilterValue, rawQuery string) map[string]schema.FilterValue {
	for pair := range strings.SplitSeq(rawQuery, "&") {
		escaped, _, _ := strings.Cut(pair, "=")
		if key, err := url.QueryUnescape(escaped); err == nil && strings.HasPrefix(key, "filter[") {
			return nil
		}
	}

	return filters
}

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
