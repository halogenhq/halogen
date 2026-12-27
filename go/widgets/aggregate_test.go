package widgets

import (
	"context"
	"net/url"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type market struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type stall struct {
	ID       int64           `json:"id"`
	Rent     numeric.Decimal `json:"rent"`
	OpenedAt time.Time       `json:"opened_at"`
	Visitors int64           `json:"visitors"`
	MarketID int64           `json:"market_id"`
	Market   *market         `json:"market,omitzero" model:"belongs_to"`
	Covered  bool            `json:"covered"`
	Trade    trade           `json:"trade"`
}

type trade string

func (t trade) Label() string { return strings.ToUpper(string(t[:1])) + string(t[1:]) }

func TestAStatIsLabelledByItsModelOrItsColumnUnlessLabelSaysOtherwise(t *testing.T) {
	if got := countOf[stall]().label; got != "Stalls" {
		t.Errorf("a count is labelled %q, not Stalls", got)
	}
	if got := over(rows.FunctionSum, func(s *stall) *int64 { return &s.Visitors }).label; got != "Visitors" {
		t.Errorf("a sum is labelled %q, not Visitors", got)
	}
	opened := func(s *stall) *time.Time { return &s.OpenedAt }
	_, err := NewStatAggregate[stall](nil).Label("Average rent").ComparePrevious(opened, -1).
		Avg(context.Background(), func(s *stall) *numeric.Decimal { return &s.Rent })
	if err == nil || !strings.HasPrefix(err.Error(), "the Average rent stat: ") {
		t.Errorf("a labelled average fails as %v", err)
	}
}

func TestAComparisonCoversOneDayAtLeast(t *testing.T) {
	opened := func(s *stall) *time.Time { return &s.OpenedAt }
	if got := NewStatAggregate[stall](nil).ComparePrevious(opened, 0).compare.period; got != schema.StatRangeDays(1) {
		t.Errorf("a comparison over 0 days covers %s", got)
	}
	_, err := NewStatAggregate[stall](nil).ComparePrevious(opened, -1).Count(context.Background())
	if err == nil || !strings.Contains(err.Error(), "give ComparePrevious one day or more") {
		t.Errorf("a comparison over -1 days fails with %v", err)
	}
}

func TestATrendStartsFromItsQueryAndDateWithTheLast30Days(t *testing.T) {
	trend := NewTrend[stall](nil, func(s *stall) *time.Time { return &s.OpenedAt })
	if trend.date != "opened_at" || trend.calendar.Interval != schema.IntervalDay || trend.last != 30 {
		t.Errorf("a trend starts by %q per %s over the last %d", trend.date, trend.calendar.Interval, trend.last)
	}
}

func TestAPartitionGroupsByABelongsToRelationshipLabelledByItsColumn(t *testing.T) {
	partition := NewPartition[stall](nil, func(s *stall) **market { return &s.Market }).
		Labels(func(m *market) *string { return &m.Name })
	if partition.problem != nil || partition.relation.ForeignKey != "market_id" || partition.title != "name" {
		t.Errorf("the partition groups by %q labelled by %q, with %v", partition.relation.ForeignKey, partition.title, partition.problem)
	}
	_, err := NewPartition[stall](nil, func(s *stall) **market { return &s.Market }).Count(context.Background())
	if err == nil || !strings.Contains(err.Error(), "give it Labels") {
		t.Errorf("a partition without labels fails with %v", err)
	}
}

func TestAValuesPartitionNamesABooleansGroupsAndAnyOtherColumnsByItsOptions(t *testing.T) {
	covered := NewValuesPartition[stall](nil, func(s *stall) *bool { return &s.Covered })
	if covered.problem != nil || covered.column != "covered" || !covered.boolean {
		t.Errorf("the partition groups by %q, a boolean %v, with %v", covered.column, covered.boolean, covered.problem)
	}
	trades := NewValuesPartition[stall](nil, func(s *stall) *trade { return &s.Trade }).EnumOptions(trade("food"), trade("crafts"))
	if want := []schema.SelectOption{{Value: "food", Label: "Food"}, {Value: "crafts", Label: "Crafts"}}; !slices.Equal(trades.options, want) {
		t.Errorf("the trades are %v, not %v", trades.options, want)
	}
	_, err := NewValuesPartition[stall](nil, func(s *stall) *trade { return &s.Trade }).Count(context.Background())
	if err == nil || !strings.Contains(err.Error(), "give it Options or EnumOptions") {
		t.Errorf("a partition by a column without options fails with %v", err)
	}
}

func TestAStatRefusesACurrencyOrALocaleItCantFormat(t *testing.T) {
	overview := NewStatsOverview(NewStat("Revenue", 1250).Money("euro"), NewStat("Visitors", 3).Locale("vi_VN"))
	_, err := overview.data(context.Background(), bind.WidgetRun{})
	for _, want := range []string{
		`the currency of the Revenue stat: "euro" isn't an ISO 4217 currency code of three letters`,
		`the locale of the Visitors stat: "vi_VN" isn't a BCP 47 language tag`,
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the overview fails with %v, not %q", err, want)
		}
	}
	if got := *NewStat("Revenue", 1250).Money("vnd").stat.Numeric.Currency; got != "VND" {
		t.Errorf("a stat's currency is %s, not VND", got)
	}
}

func TestAChartRefusesALocaleItCantFormat(t *testing.T) {
	_, err := NewBarChart().Locale("vi_VN").data(context.Background(), bind.WidgetRun{})
	if want := `the chart's locale: "vi_VN" isn't a BCP 47 language tag`; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the chart fails with %v, not %q", err, want)
	}
	if _, err := NewBarChart().Locale("vi-VN").data(context.Background(), bind.WidgetRun{}); err != nil {
		t.Errorf("a chart in vi-VN fails with %v", err)
	}
}

func TestAStatCoversTheRangeThatTheUserPicksAmongItsOwn(t *testing.T) {
	opened := func(s *stall) *time.Time { return &s.OpenedAt }
	picking := func(picked string) *Context[struct{}, struct{}] {
		return &Context[struct{}, struct{}]{ctx: context.Background(), run: bind.WidgetRun{Query: url.Values{"range": {picked}}}}
	}
	week, month := schema.StatRangeDays(7), schema.StatRangeDays(30)
	stat := NewStatAggregate[stall](nil).ComparePrevious(opened, 30).Ranges(picking("7d"), week, month, week, schema.StatRangeMonthToDate)
	if !slices.Equal(stat.ranges, []schema.StatRange{week, month, schema.StatRangeMonthToDate}) || stat.picked != week {
		t.Errorf("the stat offers %v and covers %q", stat.ranges, stat.picked)
	}
	if stat := NewStatAggregate[stall](nil).Ranges(picking("ytd"), week, month); stat.picked != "" {
		t.Errorf("a range that the stat doesn't offer is picked: %q", stat.picked)
	}
	for _, c := range []struct {
		stat *StatAggregate[stall]
		want string
	}{
		{NewStatAggregate[stall](nil).Ranges(picking(""), week), "offers ranges of the date that ComparePrevious names"},
		{NewStatAggregate[stall](nil).ComparePrevious(opened, 90).Ranges(picking(""), week, month), "covers 90d until the user picks a range"},
		{NewStatAggregate[stall](nil).ComparePrevious(opened, 7).Ranges(picking(""), week, schema.StatRangeDays(0)), `"0d" isn't a range`},
	} {
		if _, err := c.stat.Count(context.Background()); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("the stat fails with %v, not %q", err, c.want)
		}
	}
}

func TestAColumnOfDaysStartsARangeOnTheFirstDayThatStartsWithinIt(t *testing.T) {
	newYork, err := time.LoadLocation("America/New_York")
	if err != nil {
		t.Fatal(err)
	}
	for at, want := range map[string]date.Date{
		"2026-12-01T05:00:00Z": {Year: 2026, Month: time.December, Day: 1},
		"2026-12-01T05:00:01Z": {Year: 2026, Month: time.December, Day: 2},
		"2026-12-01T04:59:59Z": {Year: 2026, Month: time.December, Day: 1},
	} {
		moment, err := time.Parse(time.RFC3339, at)
		if err != nil {
			t.Fatal(err)
		}
		if got := firstDay(moment, newYork); got != want {
			t.Errorf("the first day from %s is %v, not %v", at, got, want)
		}
	}
	if !holdsDays[date.Date]() || !holdsDays[*date.Date]() || holdsDays[*time.Time]() {
		t.Error("a column of days isn't told from one of moments")
	}
}
