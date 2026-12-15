package widgets

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/i18n"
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
		{"a stats overview given a span", New(overview{}).ColumnSpan(1), &half},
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

func TestAWidgetsWordsReadInTheLocaleOfItsRequest(t *testing.T) {
	catalog := i18n.NewCatalog("newsroom", "month", "none", "nobody", "invite").
		Messages("en", []byte(`{"month": "In the last 30 days", "none": "No readers", "nobody": "Readers show here.", "invite": "Invite a reader"}`)).
		Messages("vi", []byte(`{"month": "Trong 30 ngày qua", "none": "Chưa có độc giả", "nobody": "Độc giả hiện ở đây.", "invite": "Mời độc giả"}`))
	empty := NewEmptyState(catalog.Label("none")).Description(catalog.Label("nobody")).Action(catalog.Label("invite"), "/admin/readers/create")
	stats := NewStatsOverview(NewStat("Published", 112).Description(catalog.Label("month")), NewStat("Pending", 4)).EmptyState(empty)
	chart := NewLineChart().EmptyState(empty)
	for locale, want := range map[string][]string{
		"vi": {"Trong 30 ngày qua", "Chưa có độc giả", "Độc giả hiện ở đây.", "Mời độc giả"},
		"en": {"In the last 30 days", "No readers", "Readers show here.", "Invite a reader"},
	} {
		ctx := i18n.WithLocale(context.Background(), locale)
		overview, growth := stats.Schema(ctx), chart.Schema(ctx)
		if got := []string{*overview.Stats[0].Description, overview.EmptyState.Heading, *overview.EmptyState.Description, growth.EmptyState.Action.Label}; !reflect.DeepEqual(got, want) {
			t.Errorf("the words in %s are %q", locale, got)
		}
		if overview.Stats[1].Description != nil || overview.EmptyState.Action.URL != "/admin/readers/create" {
			t.Errorf("the overview in %s is %+v", locale, overview)
		}
	}
}
