package widgets

import (
	"context"
	"reflect"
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
