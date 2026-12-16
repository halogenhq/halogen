package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"math"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/pagination"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// TableSource reads one page of rows for the current user without querying a model.
type TableSource[R, U any] interface {
	Capabilities() SourceCapabilities
	Records(context.Context, SourceQuery, *U) (SourcePage[R], error)
}

// SourceCapabilities names the sorts, search and filters a source supports.
type SourceCapabilities struct {
	Sortable   []string
	Searchable bool
	Filterable []string
}

// SourceQuery holds the requested page and the operations the table offers.
type SourceQuery struct {
	Search        string
	Sort          []schema.SortLevel
	Filters       map[string]schema.FilterValue
	Page, PerPage int
}

// Offset returns the number of rows before the page.
func (q SourceQuery) Offset() int {
	if q.Page <= 1 || q.PerPage <= 0 {
		return 0
	}
	if q.Page-1 > math.MaxInt/q.PerPage {
		return math.MaxInt
	}
	return (q.Page - 1) * q.PerPage
}

// Limit returns how many rows a source without a total returns at most: the
// page's and the one after it, which tells that another page follows.
func (q SourceQuery) Limit() int {
	return q.PerPage + 1
}

// SourcePage holds the rows in order. With a total it holds the page's rows,
// and without one up to the query's Limit: a row past the page offers a next
// page.
type SourcePage[R any] struct {
	Rows  []R
	Total *int
}

// SourceTable binds a table to a source and a field that uniquely identifies each row.
type SourceTable[R any, U auth.Authenticatable] struct {
	source  TableSource[R, U]
	key     string
	list    bind.Table
	problem error
	title   func(row *R) string
}

// NewSourceTable builds a table over rows of R. Every paginated sort ends with the key.
func NewSourceTable[R any, U auth.Authenticatable, K any, T TableSchema](source TableSource[R, U], key func(*R) *K, build func(*R) T) *SourceTable[R, U] {
	probe, p := bind.NewProbe[R]()
	field, keyErr := probe.Resolve(key(p))
	list, err := build(p).BindTable(probe, field.Column)
	t := &SourceTable[R, U]{source: source, key: field.Column, list: list}
	t.problem = errors.Join(keyErr, err, t.check(source.Capabilities()))
	return t
}

func (t *SourceTable[R, U]) check(c SourceCapabilities) error {
	var problems []error
	list := &t.list
	if list.Cursor {
		problems = append(problems, errors.New("a table source takes numbered pages, so remove cursor pagination"))
	}
	for _, modelOnly := range []struct {
		has  bool
		what string
	}{
		{len(list.Tabs) > 0, "tabs, which narrow a model's query"},
		{len(list.Groups) > 0, "groups, which order a model's query"},
		{list.Reorder != nil, "Reorderable, which writes the positions through a model's query"},
	} {
		if modelOnly.has {
			problems = append(problems, fmt.Errorf("the table has %s: the source lists the records itself, from the list's query", modelOnly.what))
		}
	}
	sortable := slices.Clone(list.Sortable)
	if first := list.Schema.DefaultSort; first != nil {
		for _, level := range append([]schema.DefaultSort{*first}, list.Schema.DefaultSortThen...) {
			if !slices.Contains(sortable, level.Column) {
				sortable = append(sortable, level.Column)
			}
		}
	}
	for _, column := range sortable {
		if !slices.Contains(c.Sortable, column) {
			problems = append(problems, fmt.Errorf("the source cannot sort by %s", column))
		}
	}
	if (!optional.Value(list.Schema.WithoutPagination) || len(c.Sortable) > 0) && !slices.Contains(c.Sortable, t.key) {
		problems = append(problems, fmt.Errorf("the source must sort by the row key %s to keep rows in order", t.key))
	}
	if len(list.Searchable) > 0 && !c.Searchable {
		problems = append(problems, errors.New("the source cannot search"))
	}
	for _, filter := range list.Filters {
		if !slices.Contains(c.Filterable, filter.Name) {
			problems = append(problems, fmt.Errorf("the source cannot apply filter %s", filter.Name))
		}
	}
	for column := range list.Summaries {
		problems = append(problems, fmt.Errorf("the source cannot summarize %s", column))
	}
	return errors.Join(problems...)
}

func (t *SourceTable[R, U]) tableFor(ctx context.Context) (*userTable, error) {
	return userTables(ctx, tableView{viewerOf[U](ctx), &t.list})
}

func (t *SourceTable[R, U]) declared(ctx context.Context, labels Labels) (schema.Resource, error) {
	seen, err := t.tableFor(ctx)
	if err != nil {
		return schema.Resource{}, err
	}
	table, err := bind.AdjustTable(ctx, seen.list.Adjustments, seen.list.Schema)
	labels = labels.In(ctx)
	return schema.Resource{Slug: labels.Slug, ModelLabel: labels.ModelLabel, PluralModelLabel: labels.PluralModelLabel, NavigationLabel: labels.NavigationLabel, RecordRouteKeyName: t.key, Table: seen.withheld.Table(table)}, err
}

// Query reads the list state from the request.
func (t *SourceTable[R, U]) Query(r *web.Request) schema.TableQuery {
	return bind.ParseQuery(r.URL.RawQuery, &t.list)
}

func (t *SourceTable[R, U]) query(list *bind.Table, hidden []string, q schema.TableQuery) SourceQuery {
	asked := SourceQuery{Page: max(1, int(optional.Value(q.Page))), PerPage: list.PageSizes[0], Filters: map[string]schema.FilterValue{}}
	if size := int(optional.Value(q.PerPage)); slices.Contains(list.PageSizes, size) {
		asked.PerPage = size
	}
	if len(list.Searchable) > 0 {
		asked.Search = bind.SearchPhrase(optional.Value(q.Search))
	}
	for _, filter := range list.Filters {
		if v, ok := q.Filters[filter.Name]; ok {
			asked.Filters[filter.Name] = v
		}
	}
	for _, level := range q.Sort {
		if slices.Contains(list.Sortable, level.Name) {
			asked.Sort = append(asked.Sort, level)
		}
	}
	if first := list.Schema.DefaultSort; len(asked.Sort) == 0 && first != nil {
		for _, level := range append([]schema.DefaultSort{*first}, list.Schema.DefaultSortThen...) {
			if !slices.Contains(hidden, level.Column) {
				asked.Sort = append(asked.Sort, schema.SortLevel{Name: level.Column, Descending: level.Descending})
			}
		}
	}
	if (len(asked.Sort) > 0 || !optional.Value(list.Schema.WithoutPagination)) && !slices.ContainsFunc(asked.Sort, func(l schema.SortLevel) bool { return l.Name == t.key }) {
		asked.Sort = append(asked.Sort, schema.SortLevel{Name: t.key})
	}
	return asked
}

func (t *SourceTable[R, U]) read(r *web.Request, query schema.TableQuery, name string) (recordList, error) {
	seen, err := t.tableFor(r)
	if err != nil {
		return recordList{}, err
	}
	list := seen.list
	asked := t.query(list, seen.hidden, query)
	read, err := t.source.Records(r, asked, auth.User[U](r))
	if err != nil {
		return recordList{}, err
	}
	columns := indexColumns(t.key, "", seen.settings)
	rows := make([]schema.ResourceRecord, len(read.Rows))
	listed := recordList{Rows: make([]any, len(rows)), FilterIndicators: map[string][]schema.FilterIndicator{}}
	for i := range read.Rows {
		row := &read.Rows[i]
		attrs, err := wireRecord(row)
		if err != nil {
			return recordList{}, err
		}
		rows[i] = list.Row(row, attrs, columns)
		if t.title != nil {
			if rows[i][schema.RecordTitle], err = json.Marshal(t.title(row)); err != nil {
				return recordList{}, err
			}
		}
		listed.Rows[i] = row
	}
	page := r.PageNamed(name, asked.PerPage)
	page.Number = asked.Page
	var paginator json.Marshaler = pagination.NewSimple(rows, page).WithQueryString()
	if read.Total != nil {
		paginator = pagination.New(rows[:min(len(rows), asked.PerPage)], *read.Total, page).WithQueryString()
	}
	var data []schema.ResourceRecord
	if listed.Records, data, err = bind.PageRecords(paginator); err != nil {
		return recordList{}, err
	}
	listed.Rows = listed.Rows[:len(data)]
	listed.CellIcons = list.CellIcons(data)

	return listed, nil
}

// Table places a source table below the page's form. Its query lives under table.
func (pg *Page[D, U]) Table[R any](t *SourceTable[R, U]) *Page[D, U] {
	pg.tableProblem = t.problem
	pg.table = func(r *web.Request) (schema.TableWidgetData, error) {
		labels := labelsOf(bind.TypeName(reflect.TypeFor[R]()))
		labels.Slug = pg.path()
		declared, err := t.declared(r, labels)
		if err != nil {
			return schema.TableWidgetData{}, err
		}
		query := t.Query(namespaced(r, "table"))
		declared.IconNodes = icons.Of(declared)
		listing, err := t.read(r, query, "table[page]")
		return schema.TableWidgetData{Resource: declared, Records: listing.Records, RecordIconNodes: icons.Named(listing.CellIcons...), Query: query, Can: schema.RecordAbilities{}, RecordActions: schema.RecordActionStates{}, Paginated: !optional.Value(declared.Table.WithoutPagination)}, err
	}
	return pg
}
