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
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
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
	engine *sourceTable
}

// A row crosses it as an any that holds an *R.
type sourceTable struct {
	users   users.Users
	records func(ctx context.Context, query SourceQuery) (rows []any, total *int, err error)
	row     string
	key     string
	list    bind.Table
	problem error
	title   func(ctx context.Context, row any) string
}

func newSourceTable[R any, U auth.Authenticatable](source TableSource[R, U], key string, list bind.Table) *sourceTable {
	return &sourceTable{
		users: users.Of[U](), row: bind.TypeName(reflect.TypeFor[R]()), key: key, list: list,
		records: func(ctx context.Context, query SourceQuery) ([]any, *int, error) {
			page, err := source.Records(ctx, query, auth.User[U](ctx))

			return rows.HeldAll(page.Rows), page.Total, err
		},
	}
}

// NewSourceTable builds a table over rows of R. Every paginated sort ends with the key.
func NewSourceTable[R any, U auth.Authenticatable, K any, T TableSchema](source TableSource[R, U], key func(*R) *K, build func(*R) T) *SourceTable[R, U] {
	keyColumn, keyErr := bind.ColumnBy(key)
	probe, p := bind.NewProbe[R]()
	list, err := bind.Declared(func() (bind.Table, error) { return build(p).BindTable(probe, keyColumn) })
	t := newSourceTable(source, keyColumn, list)
	var expansion error
	if list.Expansion != nil {
		expansion = errors.New("a page's source table has no endpoint that reads a row's expansion, so remove Expand")
	}
	t.problem = errors.Join(keyErr, err, expansion, t.check(source.Capabilities()), secretRows(reflect.TypeFor[R]()))

	return &SourceTable[R, U]{t}
}

func (t *sourceTable) check(c SourceCapabilities) error {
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
		{list.Board != nil, "a Board, which groups a model's query"},
		{list.Calendar != nil, "a Calendar, which narrows a model's query"},
		{list.Tree != nil, "a Tree, which reads a relationship of a model"},
		{list.Reorder != nil, "Reorderable, which writes the positions through a model's query"},
	} {
		if modelOnly.has {
			problems = append(problems, fmt.Errorf("the table has %s: the source lists the records itself, from the list's query, so remove it", modelOnly.what))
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
			problems = append(problems, fmt.Errorf("the source cannot sort by %s: sort by it and name it in Sortable, or remove the sort", column))
		}
	}
	if (!optional.Value(list.Schema.WithoutPagination) || len(c.Sortable) > 0) && !slices.Contains(c.Sortable, t.key) {
		problems = append(problems, fmt.Errorf("the source must sort by the row key %s to keep rows in order: sort by it last, and name it in Sortable", t.key))
	}
	if len(list.Searchable) > 0 && !c.Searchable {
		problems = append(problems, errors.New("the source cannot search: search there and set Searchable, or remove the search"))
	}
	for _, filter := range list.Filters {
		if !slices.Contains(c.Filterable, filter.Name) {
			problems = append(problems, fmt.Errorf("the source cannot apply filter %s: apply it and name it in Filterable, or remove the filter", filter.Name))
		}
	}
	for _, name := range bind.CustomSummaries(list.Summaries) {
		problems = append(problems, fmt.Errorf("the source has no query for the aggregate of the custom summary %s: remove it", name))
	}
	return errors.Join(problems...)
}

func (t *sourceTable) tableFor(ctx context.Context) (*userTable, error) {
	return userTables(ctx, tableView{viewer: viewerOf(ctx, t.users), table: &t.list})
}

func (t *sourceTable) declaredFor(ctx context.Context, slug string) (schema.Resource, error) {
	seen, err := t.tableFor(ctx)
	if err != nil {
		return schema.Resource{}, err
	}
	table, err := bind.AdjustTable(ctx, seen.list.Adjustments, seen.list.Schema)
	if err != nil {
		return schema.Resource{}, err
	}
	table, err = shownExpansion(bind.SearchLabels(seen.withheld.Table(table), bind.SearchNames(ctx, seen.list.UnshownSearch)), seen.expansion)
	labels := labelsOf(t.row)
	return schema.Resource{Slug: slug, ModelLabel: labels.ModelLabel, PluralModelLabel: labels.PluralModelLabel, NavigationLabel: labels.NavigationLabel, RecordRouteKeyName: t.key, Table: table}, err
}

// Query reads the list state from the request.
func (t *SourceTable[R, U]) Query(r *web.Request) schema.TableQuery {
	return bind.ParseQuery(r.URL.RawQuery, &t.engine.list)
}

func (t *sourceTable) query(list *bind.Table, hidden []string, q schema.TableQuery) SourceQuery {
	asked := SourceQuery{Page: max(1, int(optional.Value(q.Page))), PerPage: list.PageSizes[0], Filters: map[string]schema.FilterValue{}}
	if size := int(optional.Value(q.PerPage)); size > 0 {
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

// read is the page that query asks for, or the first limit rows where it isn't 0.
func (t *sourceTable) read(r *web.Request, seen *userTable, query schema.TableQuery, limit int) (recordList, error) {
	list := seen.list
	asked := t.query(list, seen.hidden, query)
	if limit > 0 {
		asked.Page, asked.PerPage = 1, limit
	}
	rows, total, err := t.records(r, asked)
	if err != nil {
		return recordList{}, err
	}
	columns := indexColumns(t.key, "", seen.settings)
	page := listPage(r, asked.PerPage, "page")
	page.Number = asked.Page
	blank := make([]schema.ResourceRecord, len(rows))
	var paginator json.Marshaler = pagination.NewSimple(blank, page).WithQueryString()
	if total != nil {
		paginator = pagination.New(blank[:min(len(blank), asked.PerPage)], *total, page).WithQueryString()
	}
	records, err := rowWriter{list: list, columns: columns, title: t.addTitle}.write(r, paginator, rows)
	if err != nil {
		return recordList{}, err
	}
	data := recordRows(records)

	return recordList{Records: records, Rows: rows[:len(data)], FilterIndicators: map[string][]schema.FilterIndicator{}, CellIcons: list.CellIcons(data)}, nil
}

func (t *sourceTable) addTitle(ctx context.Context, row schema.ResourceRecord, record any) error {
	if t.title == nil {
		return nil
	}
	encoded, err := json.Marshal(t.title(ctx, record))
	row[schema.RecordTitle] = encoded

	return err
}

// Table places a source table below the page's form. Its query lives under
// table. An image on a private disk shows to nobody, since no policy says who
// may view a row.
func (pg *Page[D, U]) Table[R any](t *SourceTable[R, U]) *Page[D, U] {
	pg.engine.table = t.engine

	return pg
}

func (pg *schemaPage) tableData(r *web.Request) (schema.TableWidgetData, error) {
	seen, err := pg.table.tableFor(r)
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	declared, err := pg.table.declaredFor(r, pg.path())
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	asked := namespaced(r, "table")
	query := bind.ParseQuery(asked.URL.RawQuery, &pg.table.list)
	declared.IconNodes = icons.Of(declared)
	listing, err := pg.table.read(asked, seen, query, 0)
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	if err := fillLoadedColumns(r, seen.list, listing); err != nil {
		return schema.TableWidgetData{}, err
	}
	if err := imageURLs(r, seen.list.Images, pg.table.key, &listing.Records, nil); err != nil {
		return schema.TableWidgetData{}, err
	}
	data := schema.TableWidgetData{Resource: declared, Records: listing.Records, RecordIconNodes: icons.Named(listing.CellIcons...), Query: query, Can: schema.RecordAbilities{}, RecordActions: schema.RecordActionStates{}, Paginated: !optional.Value(declared.Table.WithoutPagination)}
	if link := seen.list.RecordURL; link != nil && len(listing.Rows) > 0 {
		data.RecordURLs = schema.RecordURLs{}
		for i, row := range recordRows(listing.Records) {
			if data.RecordURLs[keyOf(row[pg.table.key])], err = safeLink(r, link, listing.Rows[i]); err != nil {
				return schema.TableWidgetData{}, err
			}
		}
	}
	if len(seen.list.Summaries) > 0 {
		data.Summaries, err = sourceSummaries(seen.list, listing)
	}

	return data, err
}

// sourceSummaries sums up the page of a source's rows: every row of the
// query when the page holds them all, else the page's alone.
func sourceSummaries(list *bind.Table, listing recordList) (*schema.TableSummaries, error) {
	summed, err := summarizeRecords(list.Summaries, recordRows(listing.Records))
	if err != nil {
		return nil, err
	}
	if isPaged(listing.Records) {
		return &schema.TableSummaries{All: schema.Null[schema.ColumnSummaries](), Page: summed}, nil
	}

	return &schema.TableSummaries{All: schema.NewNullable(summed)}, nil
}
