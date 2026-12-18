package widgets

import (
	"testing"
	"time"

	"halogenhq.dev/halogen/schema"
)

func TestAnHourlyTrendLabelsItsBucketsWithTheirMomentInUTC(t *testing.T) {
	value := TrendValue{Start: time.Date(2026, time.November, 30, 14, 0, 0, 0, time.UTC), Interval: schema.IntervalHour}
	if value.Label() != "2026-11-30T14:00:00Z" {
		t.Errorf("an hour's bucket is labelled %s", value.Label())
	}
}
