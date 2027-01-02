package widgets

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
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

// Its Name gives it another name than its type's.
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
	catalog := langtest.Words{"In the last 30 days": "Trong 30 ngày qua", "No readers": "Chưa có độc giả", "Readers show here.": "Độc giả hiện ở đây.", "Invite a reader": "Mời độc giả", "Published": "Đã đăng", "Readers": "Độc giả"}
	empty := NewEmptyState("No readers").Description("Readers show here.").Action("Invite a reader", "/admin/readers/create")
	stats := NewStatsOverview(NewStat("Published", 112).Description("In the last 30 days"), NewStat("Pending", 4)).EmptyState(empty)
	chart := NewLineChart().EmptyState(empty).Dataset(NewDataset("Readers", 3, 5))
	for locale, want := range map[string][]string{
		"vi": {"Đã đăng", "Trong 30 ngày qua", "Chưa có độc giả", "Độc giả hiện ở đây.", "Mời độc giả", "Độc giả"},
		"en": {"Published", "In the last 30 days", "No readers", "Readers show here.", "Invite a reader", "Readers"},
	} {
		ctx := catalog.In(t, locale)
		overview, growth := stats.Schema(ctx), chart.Schema(ctx)
		if got := []string{overview.Stats[0].Label, *overview.Stats[0].Description, overview.EmptyState.Heading, *overview.EmptyState.Description, growth.EmptyState.Action.Label, growth.Datasets[0].Label}; !reflect.DeepEqual(got, want) {
			t.Errorf("the words in %s are %q", locale, got)
		}
		if overview.Stats[1].Description != nil || overview.EmptyState.Action.URL != "/admin/readers/create" {
			t.Errorf("the overview in %s is %+v", locale, overview)
		}
	}
}

var headings = langtest.Words{"Orders to ship": "Đơn chờ giao", "Paid, not sent": "Đã trả tiền, chưa gửi"}

type headed struct{}

func (headed) Heading(ctx context.Context, _ *Context[struct{}, struct{}]) string {
	return i18n.LabelOf("Orders to ship").Message(ctx)
}

func (headed) Description(ctx context.Context, _ *Context[struct{}, struct{}]) string {
	return i18n.LabelOf("Paid, not sent").Message(ctx)
}

func (headed) Content(context.Context, *Context[struct{}, struct{}]) (*StatsOverview, error) {
	return NewStatsOverview(), nil
}

// Its Heading and its Description read no request.
type headedWithoutContext struct{}

func (headedWithoutContext) Heading(*Context[struct{}, struct{}]) string { return "Orders to ship" }

func (headedWithoutContext) Description() string { return "Paid, not sent" }

func (headedWithoutContext) Content(context.Context, *Context[struct{}, struct{}]) (*StatsOverview, error) {
	return NewStatsOverview(), nil
}

func TestAWidgetsHeadingAndDescriptionReadTheLocaleOfTheirRequest(t *testing.T) {
	target := bind.WidgetTarget{User: reflect.TypeFor[struct{}](), Filters: reflect.TypeFor[struct{}]()}
	bound, err := New(headed{}).BindWidget(target)
	if err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string][2]string{"vi": {"Đơn chờ giao", "Đã trả tiền, chưa gửi"}, "en": {"Orders to ship", "Paid, not sent"}} {
		ctx := headings.In(t, locale)
		if got := [2]string{bound.Heading(ctx, bind.WidgetRun{}), bound.Description(ctx, bind.WidgetRun{})}; got != want {
			t.Errorf("the heading and the description in %s are %q", locale, got)
		}
	}
	_, err = New(headedWithoutContext{}).BindWidget(target)
	for _, method := range []string{"Heading", "Description"} {
		if want := fmt.Sprintf("the headed-without-context widget has a %s method that the panel can't call: give it the signature %[1]s(ctx context.Context, c *widgets.Context[struct {}, struct {}]) string", method); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("a %s without the request's context binds with %v", method, err)
		}
	}
}

func TestAStatSendsAMomentASizeAndALengthOfTimeForTheBrowserToWrite(t *testing.T) {
	at := time.Date(2026, 12, 17, 16, 30, 0, 0, time.FixedZone("ICT", 7*60*60))
	newest := NewStat("Newest backup", Since(at)).
		Description("Takes :size, in :took").
		DescriptionValue("size", Bytes(1_250_000_000)).
		DescriptionValue("took", Duration(125*time.Second))
	overview := NewStatsOverview(newest, NewStat("Ends at", Time(at)), NewStat("Size", Bytes(12)).Money("USD"))

	sent, err := json.Marshal(overview.Schema(context.Background()).Stats[:2], json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"description":"Takes :size, in :took","descriptionValues":{"size":{"format":{"type":"bytes"},"value":1250000000},"took":{"format":{"type":"duration"},"value":125}},"label":"Newest backup","value":"2026-12-17T09:30:00Z","valueFormat":{"type":"moment","format":"since"}},{"label":"Ends at","value":"2026-12-17T09:30:00Z","valueFormat":{"type":"moment","format":"time"}}]`
	if string(sent) != want {
		t.Errorf("the stats are %s", sent)
	}
	if _, err := overview.data(context.Background(), bind.WidgetRun{}); err == nil || !strings.Contains(err.Error(), "the Size stat's value is a moment, a size or a length of time, which Money doesn't write") {
		t.Errorf("a size with money fails the data with %v", err)
	}
}
