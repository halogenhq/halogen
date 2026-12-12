package widgets

import (
	"context"
	"strings"
	"testing"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/bind"
)

func TestADecimalAverageRoundsHalfToEven(t *testing.T) {
	for _, test := range []struct {
		sum   string
		count int64
		want  string
	}{
		{"5", 2, "2"},
		{"7", 2, "4"},
		{"-5", 2, "-2"},
		{"-7", 2, "-4"},
		{"0.05", 2, "0.02"},
		{"0.15", 2, "0.08"},
		{"10.00", 3, "3.33"},
		{"-0.01", 3, "0.00"},
		{"123456789012345678901234.56", 2, "61728394506172839450617.28"},
	} {
		sum := numeric.MustParse(test.sum)
		got := decimalAverage(&sum, test.count)
		if got == nil || got.String() != test.want {
			t.Errorf("%s over %d averages %v, not %s", test.sum, test.count, got, test.want)
		}
	}
	if got := decimalAverage(nil, 0); got != nil {
		t.Errorf("no value averages %v, not nothing", got)
	}
}

type stall struct {
	ID       int64           `json:"id"`
	Rent     numeric.Decimal `json:"rent"`
	OpenedAt time.Time       `json:"opened_at"`
	Visitors int64           `json:"visitors"`
}

func TestAStatIsLabelledByItsModelOrItsColumnUnlessLabelSaysOtherwise(t *testing.T) {
	if got := Count[stall](nil).label; got != "Stalls" {
		t.Errorf("a count is labelled %q, not Stalls", got)
	}
	if got := Sum(nil, func(s *stall) *int64 { return &s.Visitors }).label; got != "Visitors" {
		t.Errorf("a sum is labelled %q, not Visitors", got)
	}
	if got := Avg(nil, func(s *stall) *numeric.Decimal { return &s.Rent }).Label("Average rent").label; got != "Average rent" {
		t.Errorf("a labelled average is labelled %q", got)
	}
}

func TestAComparisonCoversOneDayAtLeast(t *testing.T) {
	opened := func(s *stall) *time.Time { return &s.OpenedAt }
	if got := Count[stall](nil).ComparePrevious(opened, 0).compare.days; got != 1 {
		t.Errorf("a comparison over 0 days covers %d", got)
	}
	_, err := Count[stall](nil).ComparePrevious(opened, -1).Stat(context.Background())
	if err == nil || !strings.Contains(err.Error(), "give ComparePrevious one day or more") {
		t.Errorf("a comparison over -1 days fails with %v", err)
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
