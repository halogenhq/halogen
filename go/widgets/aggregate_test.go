package widgets

import (
	"context"
	"encoding/json/v2"
	"os"
	"strings"
	"testing"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// TestADecimalAverageRoundsATieAwayFromZero runs every case of
// conformance/vectors/averages.json, which every language passes.
func TestADecimalAverageRoundsATieAwayFromZero(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/averages.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Sum     string `json:"sum"`
			Count   int64  `json:"count"`
			Average string `json:"average"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("averages.json has no cases")
	}
	for _, c := range vectors.Cases {
		sum := numeric.MustParse(c.Sum)
		got := decimalAverage(&sum, c.Count)
		if got == nil || got.String() != c.Average {
			t.Errorf("%s over %d averages %v, not %s", c.Sum, c.Count, got, c.Average)
		}
	}
	if got := decimalAverage(nil, 0); got != nil {
		t.Errorf("no value averages %v, not nothing", got)
	}
}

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
}

func TestAStatIsLabelledByItsModelOrItsColumnUnlessLabelSaysOtherwise(t *testing.T) {
	if got := countOf[stall]().label; got != "Stalls" {
		t.Errorf("a count is labelled %q, not Stalls", got)
	}
	if got := over(functionSum, func(s *stall) *int64 { return &s.Visitors }).label; got != "Visitors" {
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
	if got := NewStatAggregate[stall](nil).ComparePrevious(opened, 0).compare.days; got != 1 {
		t.Errorf("a comparison over 0 days covers %d", got)
	}
	_, err := NewStatAggregate[stall](nil).ComparePrevious(opened, -1).Count(context.Background())
	if err == nil || !strings.Contains(err.Error(), "give ComparePrevious one day or more") {
		t.Errorf("a comparison over -1 days fails with %v", err)
	}
}

func TestATrendStartsFromItsQueryAndDateWithTheLast30Days(t *testing.T) {
	trend := NewTrend[stall](nil, func(s *stall) *time.Time { return &s.OpenedAt })
	if trend.date != "opened_at" || trend.interval != schema.IntervalDay || trend.last != 30 {
		t.Errorf("a trend starts by %q per %s over the last %d", trend.date, trend.interval, trend.last)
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
