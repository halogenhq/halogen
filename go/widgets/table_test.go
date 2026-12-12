package widgets

import (
	"context"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// order is a fixture of a model whose records a table widget lists.
type order struct {
	ID       int64     `json:"id"`
	Number   string    `json:"number"`
	Status   string    `json:"status"`
	PlacedAt time.Time `json:"placed_at"`
}

// status is a fixture of a filter's value of a string type.
type status string

// tableDefaults returns what widget hands the panel's table, or the error
// that its data fails with.
func tableDefaults(widget *TableWidget[order]) (bind.TableDefaults, error) {
	var defaults bind.TableDefaults
	_, err := widget.data(context.Background(), bind.WidgetRun{Table: func(_ context.Context, model reflect.Type, d bind.TableDefaults) (any, error) {
		if model != reflect.TypeFor[order]() {
			return nil, nil
		}
		defaults = d
		return schema.TableWidgetData{}, nil
	}})

	return defaults, err
}

func TestATableWidgetHandsThePanelWhatItsQueryStringReadsWhereItSetsNothing(t *testing.T) {
	defaults, err := tableDefaults(NewTableWidget[order]().
		Columns(func(o *order) []any { return []any{&o.Number, &o.PlacedAt} }).
		DefaultSort(func(o *order) *time.Time { return &o.PlacedAt }, table.SortDirectionAsc).
		Filter(table.TabKey, "processing").
		Filter("status", []status{"open", "paid"}).
		PerPage(25).
		RecordActions())
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Equal(defaults.Columns, []string{"number", "placed_at"}) {
		t.Errorf("the widget shows the columns %v", defaults.Columns)
	}
	if defaults.Sort == nil || *defaults.Sort != (schema.SortLevel{Name: "placed_at"}) {
		t.Errorf("the widget sorts by %v, not by placed_at from the oldest", defaults.Sort)
	}
	if defaults.Filters[table.TabKey].Value != "processing" || !slices.Equal(defaults.Filters["status"].Values, []string{"open", "paid"}) {
		t.Errorf("the widget's filters are %v", defaults.Filters)
	}
	if defaults.PerPage != 25 || !defaults.RecordActions || defaults.WithoutPagination {
		t.Errorf("the widget pages by %d, with record actions %t and without pagination %t", defaults.PerPage, defaults.RecordActions, defaults.WithoutPagination)
	}
}

func TestATableWidgetsLimitShowsTheFirstRecordsWithoutAPager(t *testing.T) {
	defaults, err := tableDefaults(NewTableWidget[order]().Limit(5))
	if err != nil {
		t.Fatal(err)
	}
	if defaults.Limit != 5 || !defaults.WithoutPagination {
		t.Errorf("a limit of 5 shows %d records, without pagination %t", defaults.Limit, defaults.WithoutPagination)
	}
}

func TestATableWidgetNarrowsTheQueryOfItsOwnModelAlone(t *testing.T) {
	narrowed := false
	defaults, err := tableDefaults(NewTableWidget[order]().QueryFunc(func(query *model.Builder[order]) *model.Builder[order] {
		narrowed = true
		return query
	}))
	if err != nil {
		t.Fatal(err)
	}
	if other := defaults.Narrow("a query of another model"); other != "a query of another model" || narrowed {
		t.Error("the widget narrows a query of another model")
	}
	defaults.Narrow(model.Query[order]())
	if !narrowed {
		t.Error("the widget doesn't narrow its model's query")
	}
}

func TestATableWidgetFailsWithWhatItsSettersFoundWrong(t *testing.T) {
	outside := ""
	_, err := tableDefaults(NewTableWidget[order]().
		Columns(func(o *order) []any { return []any{&o.Number, &outside} }).
		Filter("placed", 3).
		Limit(0))
	for _, want := range []string{
		"its columns: a field of type string isn't a column of order",
		"its filter placed: its value is of type int: give a text, a list of texts or a schema.FilterValue",
		"it shows at most 0 records: give Limit one or more",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the widget's data fails with %v, which doesn't say %q", err, want)
		}
	}
}

func TestATableWidgetSpansTheGridAndNamesItsModel(t *testing.T) {
	target := bind.WidgetTarget{User: reflect.TypeFor[struct{}](), Filters: reflect.TypeFor[struct{}]()}

	bound, err := New(latestOrders{}).BindWidget(target)
	if err != nil {
		t.Fatal(err)
	}
	if bound.Component != "TableWidget" || bound.Model != reflect.TypeFor[order]() {
		t.Errorf("the widget is a %s of %v", bound.Component, bound.Model)
	}
	if want := (&schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}); !reflect.DeepEqual(bound.ColumnSpan, want) {
		t.Errorf("the widget spans %v, not the grid's width", bound.ColumnSpan)
	}
}

type latestOrders struct{}

func (latestOrders) Content(context.Context, *Context[struct{}, struct{}]) (*TableWidget[order], error) {
	return NewTableWidget[order](), nil
}
