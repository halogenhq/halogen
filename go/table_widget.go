package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

func (p *panel) tableData(r *web.Request, model reflect.Type, defaults bind.TableDefaults) (schema.TableWidgetData, error) {
	resource, ok := p.resourceOf(model)
	if !ok {
		return schema.TableWidgetData{}, &web.Error{Status: http.StatusNotFound}
	}

	return p.tableOf(r, resource, defaults)
}

// widgetTable is a table widget's data, with the list that shows the same records.
func (p *panel) widgetTable(r *web.Request, model reflect.Type, defaults bind.TableDefaults) (schema.TableWidgetData, error) {
	data, err := p.tableData(r, model, defaults)
	resource, _ := p.resourceOf(model)
	if err != nil || defaults.Scope != nil || resource.isNested() || !resource.hasPages() {
		return data, err
	}
	list, err := pageURL(r, resource, "index", "")
	data.ListURL = &list

	return data, err
}

// canLists reports, for each of listed, whether the user on ctx may open its list, asking the policy once for each. The
// host may build a resource afresh each time that it names it.
func (p *panel) canLists(ctx context.Context, listed []any) ([]bool, error) {
	can, asked := make([]bool, len(listed)), map[*resource]bool{}
	for i, named := range listed {
		resource, err := p.listOf(named)
		if err != nil {
			return nil, err
		}
		if resource == nil {
			continue
		}
		if _, ok := asked[resource]; !ok {
			if asked[resource], err = isAllowed(resource.authorizeViewAny(ctx)); err != nil {
				return nil, err
			}
		}
		can[i] = asked[resource]
	}

	return can, nil
}

// listOf returns the panel's own resource that the host names, nil when the panel has no such list, such as one under a parent.
func (p *panel) listOf(named any) (*resource, error) {
	declaration, ok := named.(interface{ declared() any })
	if !ok {
		return nil, nil
	}
	own, ok := declaration.declared().(*resource)
	if !ok {
		return nil, nil
	}
	if err := own.boot(); err != nil {
		return nil, err
	}
	for _, resource := range p.resources {
		if !resource.isNested() && resource.hasPages() && resource.labels.Slug == own.labels.Slug && resource.modelType() == own.modelType() {
			return resource, nil
		}
	}

	return nil, nil
}

// tableOf is a page of resource's records, as a table widget shows them, which the query string of r asks for, from
// defaults where it asks for nothing.
func (p *panel) tableOf(r *web.Request, resource *resource, defaults bind.TableDefaults) (schema.TableWidgetData, error) {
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
	if defaults.WithoutSearch {
		declared.Table, r = unsearched(declared.Table), withoutSearch(r)
	}
	asked, _ := url.ParseQuery(r.URL.RawQuery)
	if layout := string(defaults.Layout); layout != "" {
		widget, method, offered := "CalendarWidget", "Calendar", declared.Table.Calendar != nil
		if defaults.Layout == schema.ListLayoutPlanner {
			widget, method, offered = "PlannerWidget", "Planner", declared.Table.Planner != nil
		}
		if !offered {
			return schema.TableWidgetData{}, fmt.Errorf("halogen: a %s shows the %s of the %s table, which has none, or none that the user sees: give it one with the table's %s", widget, layout, resource.Labels().Slug, method)
		}
		r = withQuery(r, "layout", layout)
		// Each layout's view goes by the layout's name.
		if defaults.View != "" && !asked.Has(layout) {
			r = withQuery(r, layout, defaults.View)
		}
	}
	opened := r
	if defaults.Tab != "" && !asked.Has("tab") {
		opened = withQuery(r, "tab", defaults.Tab)
	}
	query, err := resource.tableQuery(opened)
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	if defaults.Sort != nil && asked.Get("sort") == "" {
		query.Sort = []schema.SortLevel{*defaults.Sort}
	}
	if defaults.PerPage > 0 {
		if most := declared.Table.MaxSelectableRecords; int64(defaults.PerPage) > most {
			return schema.TableWidgetData{}, fmt.Errorf("halogen: TableWidget.PerPage(%d) can't page the %s table, whose pages hold up to %d records, its MaxSelectableRecords", defaults.PerPage, resource.Labels().Slug, most)
		}
		size := int64(defaults.PerPage)
		declared.Table.PaginationPageOptions = bind.JoinSize(declared.Table.PaginationPageOptions, size)
		if text := asked.Get("per_page"); text == "" || text == strconv.FormatInt(size, 10) {
			query.PerPage = &size
		}
	}
	maps.Copy(query.Filters, unaskedFilters(defaults.Filters, r.URL.RawQuery))
	limit := 0
	if defaults.WithoutPagination {
		limit = defaults.Limit
		if limit == 0 {
			limit = resource.resolved.list.PageSize(query)
		}
	}

	return p.drawnTable(r, resource, declared, query, limit, defaults)
}

// drawnTable reads the records that query asks for, limit of them on one page or a page of the list's own size for 0,
// as declared, the resource that r's user sees, draws them.
func (p *panel) drawnTable(r *web.Request, resource *resource, declared schema.Resource, query schema.TableQuery, limit int, defaults bind.TableDefaults) (schema.TableWidgetData, error) {
	listing, summaries, err := resource.records.widgetRecords(r, resource, defaults.Scope, query, limit)
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	// The related resource is the panel's, of its users.
	pg := (&resourcePages{panel: p, resource: resource}).reading()
	data := schema.TableWidgetData{
		Resource:      declared,
		Records:       listing.Records,
		Can:           schema.RecordAbilities{},
		RecordActions: schema.RecordActionStates{},
		PlannerRows:   listing.PlannerRows,
		Query:         query,
		Paginated:     !defaults.WithoutPagination,
	}
	if summarizes(declared.Table) {
		if data.Summaries, err = summaries(); err != nil {
			return schema.TableWidgetData{}, err
		}
	}
	links := schema.RecordURLs{}
	for _, row := range listing.Rows {
		key, err := resource.routeKeyOf(row)
		if err != nil {
			return schema.TableWidgetData{}, err
		}
		if data.Can[key], err = pg.abilities(r, row); err != nil {
			return schema.TableWidgetData{}, err
		}
		if err := pg.addWidgetRecordURL(r, row, data.Can[key], links); err != nil {
			return schema.TableWidgetData{}, err
		}
		if !defaults.RecordActions {
			continue
		}
		if data.RecordActions[key], err = pg.actionStates(r, pg.placed(placeRecord), row); err != nil {
			return schema.TableWidgetData{}, err
		}
	}
	if len(links) > 0 {
		data.RecordURLs = links
	}
	if err := pg.completeRows(r, listing); err != nil {
		return schema.TableWidgetData{}, err
	}
	data.Resource.IconNodes = icons.Of(data.Resource)
	data.RecordIconNodes = recordIconNodes(listing.CellIcons, data.RecordActions)

	return data, nil
}

// keepColumns returns those of columns that names asks for, in its order. One that the list hides until its user shows it
// is shown, as it is asked for by name.
func keepColumns(columns []schema.Column, names []string) []schema.Column {
	kept := []schema.Column{}
	for _, name := range names {
		index := slices.IndexFunc(columns, func(column schema.Column) bool {
			var named string
			return json.Unmarshal(column.Props["name"], &named) == nil && named == name
		})
		if index >= 0 {
			column := columns[index]
			column.Props = maps.Clone(column.Props)
			delete(column.Props, "toggledHiddenByDefault")
			kept = append(kept, column)
		}
	}

	return kept
}

// unsearched returns table without its search and those of its columns.
func unsearched(table schema.Table) schema.Table {
	table.Searchable, table.SearchLabels = nil, nil
	table.Columns = slices.Clone(table.Columns)
	for i, column := range table.Columns {
		props := maps.Clone(column.Props)
		props["searchable"] = jsontext.Value("false")
		delete(props, "searchableIndividually")
		table.Columns[i].Props = props
	}

	return table
}

func withoutSearch(r *web.Request) *web.Request {
	inner := r.Clone(r.Context())
	kept := slices.DeleteFunc(strings.Split(inner.URL.RawQuery, "&"), func(pair string) bool {
		escaped, _, _ := strings.Cut(pair, "=")
		key, err := url.QueryUnescape(escaped)

		return err == nil && (key == "search" || strings.HasPrefix(key, "search_columns["))
	})
	inner.URL.RawQuery = strings.Join(kept, "&")

	return r.WithHTTP(inner)
}

func withQuery(r *web.Request, key, value string) *web.Request {
	inner := r.Clone(r.Context())
	inner.URL.RawQuery = strings.TrimPrefix(inner.URL.RawQuery+"&"+key+"="+url.QueryEscape(value), "&")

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
