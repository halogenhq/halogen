package widgets

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type overview struct{}

func (overview) Content(context.Context, *Context[struct{}, struct{}]) (*StatsOverview, error) {
	return NewStatsOverview(), nil
}

type trend struct{}

func (trend) Content(context.Context, *Context[struct{}, struct{}]) (*Chart, error) {
	return NewLineChart(), nil
}

func TestAStatsOverviewSpansTheGridUnlessItsItemSaysOtherwise(t *testing.T) {
	target := bind.WidgetTarget{User: reflect.TypeFor[struct{}](), Filters: reflect.TypeFor[struct{}]()}
	half := schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(1))}
	for _, test := range []struct {
		name string
		item *Item
		want *schema.Responsive[schema.ColumnSpan]
	}{
		{"a stats overview", New(overview{}), &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}},
		{"a stats overview given a span", New(overview{}).ColumnSpan(half), &half},
		{"a chart", New(trend{}), nil},
	} {
		bound, err := test.item.BindWidget(target)
		if err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(bound.ColumnSpan, test.want) {
			t.Errorf("%s spans %v, not %v", test.name, bound.ColumnSpan, test.want)
		}
	}
}

// renamed is a widget whose Name gives it another name than its type's.
type renamed struct{ name string }

func (r renamed) Name() string { return r.name }

func (renamed) Content(context.Context, *Context[struct{}, struct{}]) (*StatsOverview, error) {
	return NewStatsOverview(), nil
}

func TestAWidgetTakesTheNameThatItsNameMethodGives(t *testing.T) {
	target := bind.WidgetTarget{User: reflect.TypeFor[struct{}](), Filters: reflect.TypeFor[struct{}]()}

	bound, err := New(renamed{"latest-orders"}).BindWidget(target)
	if err != nil {
		t.Fatal(err)
	}
	if bound.Name != "latest-orders" {
		t.Errorf("the widget is named %s, not latest-orders", bound.Name)
	}
	if _, err := New(renamed{"Latest orders"}).BindWidget(target); err == nil || !strings.Contains(err.Error(), `the renamed widget's name "Latest orders" isn't in kebab case`) {
		t.Errorf("a name out of kebab case binds with %v", err)
	}
}
