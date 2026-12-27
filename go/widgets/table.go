package widgets

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"reflect"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// TableWidget is a table of the records of the model M's resource in the
// panel: its columns, search, sort, filters and pages, over the records
// that the resource lets the user reach, which its policy must let them
// list. The widget shows only to such a user, across the grid's width.
//
// The table keeps its state in the page's query string under the widget's
// name, as latest-orders[page]=2, apart from the page's own and other
// widgets'. Its setters say what a query string that sets nothing reads,
// and narrow the records:
//
//	func (LatestOrders) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Order], error) {
//		return widgets.NewTableWidget[models.Order]().
//			Columns(func(o *models.Order) []any { return []any{&o.Number, &o.Total} }).
//			DefaultSort(func(o *models.Order) *time.Time { return &o.PlacedAt }, table.SortDirectionDesc).
//			Limit(5), nil
//	}
type TableWidget[M any] struct {
	defaults bind.TableDefaults
	problems []error
}

// NewTableWidget returns a table widget of the records of M's resource,
// with the resource's table as it is.
func NewTableWidget[M any]() *TableWidget[M] {
	return &TableWidget[M]{}
}

// Columns shows only the columns of the fields that columns returns,
// pointers to fields of its probe, in that order. One that the list hides
// until the user shows it is shown, and one that the user may not see isn't.
func (t *TableWidget[M]) Columns(columns func(p *M) []any) *TableWidget[M] {
	names, err := bind.ColumnsBy(columns)
	if err != nil {
		t.problems = append(t.problems, fmt.Errorf("its columns: %w", err))
	}
	t.defaults.Columns = append([]string{}, names...)

	return t
}

// Scope keeps the widget to the records that scope keeps of the resource's
// for the user, such as the pending comments alone. The table's search,
// filters and sort apply within them. The function reads what it needs of
// the widget's Context through its closure.
func (t *TableWidget[M]) Scope(scope func(query *model.Builder[M]) *model.Builder[M]) *TableWidget[M] {
	t.defaults.Scope = bind.ScopeOf(scope)
	t.problems = append(t.problems, bind.Narrowed{Scope: t.defaults.Scope}.Problem("its"))

	return t
}

// DefaultSort sorts the records by the column of field, a sortable column
// of the table, in direction, rather than by the table's default sort,
// while the query string sorts by none.
func (t *TableWidget[M]) DefaultSort[V any](field func(p *M) *V, direction table.SortDirection) *TableWidget[M] {
	column, err := columnOf(field)
	if err != nil {
		t.problems = append(t.problems, fmt.Errorf("its default sort: %w", err))
		return t
	}
	t.defaults.Sort = &schema.SortLevel{Name: column, Descending: direction == table.SortDirectionDesc}

	return t
}

// PerPage shows perPage records a page rather than the table's default
// size. It must be one of the page sizes that the resource's table offers,
// which its Paginated sets: a size that it doesn't offer fails the widget's
// data, rather than show the default size unnoticed.
func (t *TableWidget[M]) PerPage(perPage int) *TableWidget[M] {
	t.defaults.PerPage = perPage

	return t
}

// WithoutPagination shows the first page of the records alone, without a
// pager: as many as Limit says, or else a page of the table's size.
func (t *TableWidget[M]) WithoutPagination() *TableWidget[M] {
	t.defaults.WithoutPagination = true

	return t
}

// Limit shows at most limit records, the first of the sort, without a
// pager, such as the five latest orders.
func (t *TableWidget[M]) Limit(limit int) *TableWidget[M] {
	if limit < 1 {
		t.problems = append(t.problems, fmt.Errorf("it shows at most %d records: give Limit one or more", limit))
		return t
	}
	t.defaults.Limit = limit
	t.defaults.WithoutPagination = true

	return t
}

// WithoutSearch leaves out the table's search input and those of its
// columns, and ignores a search in the query string.
func (t *TableWidget[M]) WithoutSearch() *TableWidget[M] {
	t.defaults.WithoutSearch = true

	return t
}

// RecordActions offers the table's record actions on each row, which run
// and are authorized as they are on the resource's list.
func (t *TableWidget[M]) RecordActions() *TableWidget[M] {
	t.defaults.RecordActions = true

	return t
}

// Filter sets the table's filter named name to value, such as one of the
// dashboard's filters, unless the query string sets the table's filters. A
// value is a text, such as a constant of a string type, a list of texts, or
// a schema.FilterValue for a filter of several fields.
func (t *TableWidget[M]) Filter(name string, value any) *TableWidget[M] {
	filter, err := filterValue(value)
	if err != nil {
		t.problems = append(t.problems, fmt.Errorf("its filter %s: %w", name, err))
		return t
	}
	if t.defaults.Filters == nil {
		t.defaults.Filters = map[string]schema.FilterValue{}
	}
	t.defaults.Filters[name] = filter

	return t
}

// Tab opens the table's tab name, unless the query string names one, as the
// user's click on a tab does:
//
//	widgets.NewTableWidget[models.Order]().Tab("processing")
func (t *TableWidget[M]) Tab(name string) *TableWidget[M] {
	t.defaults.Tab = name

	return t
}

func filterValue(value any) (schema.FilterValue, error) {
	if filter, ok := value.(schema.FilterValue); ok {
		return filter, nil
	}
	v := reflect.ValueOf(value)
	switch {
	case v.Kind() == reflect.String:
		return schema.FilterValue{Value: v.String()}, nil
	case (v.Kind() == reflect.Slice || v.Kind() == reflect.Array) && v.Type().Elem().Kind() == reflect.String:
		values := make([]string, v.Len())
		for i := range values {
			values[i] = v.Index(i).String()
		}
		return schema.FilterValue{Values: values}, nil
	}

	return schema.FilterValue{}, fmt.Errorf("its value is of type %T: give a text, a list of texts or a schema.FilterValue", value)
}

func (*TableWidget[M]) component() string { return "TableWidget" }

func (*TableWidget[M]) whenVisible() bool { return false }

func (*TableWidget[M]) model() reflect.Type { return reflect.TypeFor[M]() }

func (*TableWidget[M]) columnSpan() schema.Responsive[schema.ColumnSpan] {
	return schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}
}

func (t *TableWidget[M]) data(ctx context.Context, run bind.WidgetRun) (any, error) {
	if err := errors.Join(t.problems...); err != nil {
		return nil, fmt.Errorf("the table widget of %s: %w", reflect.TypeFor[M]().Name(), err)
	}
	if run.Table == nil {
		return nil, errors.New("a table widget shows on a panel's page alone")
	}
	defaults := t.defaults
	defaults.Filters = maps.Clone(defaults.Filters)

	return run.Table(ctx, reflect.TypeFor[M](), defaults)
}
