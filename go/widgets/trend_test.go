package widgets

import (
	"testing"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
)

func TestAWeeklyTrendStartsOnMondayFillsEmptyWeeksAndMarksTheCurrentOnePartial(t *testing.T) {
	trend := &Trend[struct{}]{aggregate: &Aggregate[struct{}]{function: functionCount}, interval: schema.IntervalWeek, weekStart: time.Monday, last: 3}
	now := time.Date(2026, time.December, 2, 15, 0, 0, 0, time.UTC)
	from, to := trend.bounds(now)
	if want := time.Date(2026, time.November, 16, 0, 0, 0, 0, time.UTC); !from.Equal(want) {
		t.Fatalf("the trend starts on %s, not %s", from, want)
	}
	if want := time.Date(2026, time.December, 7, 0, 0, 0, 0, time.UTC); !to.Equal(want) {
		t.Fatalf("the trend ends before %s, not %s", to, want)
	}
	days := []bucket{
		{start: time.Date(2026, time.November, 17, 0, 0, 0, 0, time.UTC), value: numeric.FromInt(2)},
		{start: time.Date(2026, time.November, 19, 0, 0, 0, 0, time.UTC), value: numeric.FromInt(1)},
		{start: time.Date(2026, time.December, 1, 0, 0, 0, 0, time.UTC), value: numeric.FromInt(4)},
	}
	values := trend.fill(from, to, now, days)
	want := []struct {
		label     string
		aggregate float64
		partial   bool
	}{{"2026-11-16", 3, false}, {"2026-11-23", 0, false}, {"2026-11-30", 4, true}}
	if len(values) != len(want) {
		t.Fatalf("the trend has %d weeks, not %d", len(values), len(want))
	}
	for i, value := range values {
		if value.Label() != want[i].label || value.Aggregate != want[i].aggregate || value.Partial != want[i].partial {
			t.Errorf("week %d is %s %v %v, not %s %v %v", i, value.Label(), value.Aggregate, value.Partial, want[i].label, want[i].aggregate, want[i].partial)
		}
	}
}

func TestAnHourlyTrendLabelsItsBucketsWithTheirMomentInUTC(t *testing.T) {
	value := TrendValue{Start: time.Date(2026, time.November, 30, 14, 0, 0, 0, time.UTC), Interval: schema.IntervalHour}
	if value.Label() != "2026-11-30T14:00:00Z" {
		t.Errorf("an hour's bucket is labelled %s", value.Label())
	}
}

func TestAnAverageOfWeeksDaysWeighsEachDayByItsRows(t *testing.T) {
	got := combine(functionAvg, false, []bucket{{value: numeric.FromInt(10), count: 1}, {value: numeric.FromInt(4), count: 3}})
	if got != 5.5 {
		t.Errorf("the week's average is %v, not 5.5", got)
	}
}

func TestAnExactAverageOfWeeksDaysDividesTheirSumsTotal(t *testing.T) {
	got := combine(functionAvg, true, []bucket{{value: numeric.MustParse("10.00"), count: 2}, {value: numeric.MustParse("0.05"), count: 2}})
	if got != 2.51 {
		t.Errorf("the week's average is %v, not 2.51, 10.05 / 4 rounded half to even", got)
	}
}
