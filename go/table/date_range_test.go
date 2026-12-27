package table

import (
	"encoding/json/v2"
	"os"
	"testing"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/schema"
)

// TestANamedRangeStandsForItsDays runs every case of
// conformance/vectors/date-ranges.json, which every language passes.
func TestANamedRangeStandsForItsDays(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/date-ranges.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Now      time.Time        `json:"now"`
			Timezone string           `json:"timezone"`
			Locale   string           `json:"locale"`
			Range    schema.DateRange `json:"range"`
			From     *date.Date       `json:"from"`
			Until    *date.Date       `json:"until"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("no range cases")
	}
	same := func(got end, want *date.Date) bool {
		return got.open == (want == nil) && (want == nil || got.day == *want)
	}
	for _, c := range vectors.Cases {
		zone, err := time.LoadLocation(c.Timezone)
		if err != nil {
			t.Fatal(err)
		}
		first, last := rangeEnds(c.Range, date.Of(c.Now.In(zone)), codes.WeekStart(c.Locale))
		if !isDateRange(string(c.Range)) || !same(first, c.From) || !same(last, c.Until) {
			t.Errorf("%s at %s in %s and %s is %+v to %+v, not %v to %v", c.Range, c.Now, c.Timezone, c.Locale, first, last, c.From, c.Until)
		}
	}
	if isDateRange("tomorrow") {
		t.Error("tomorrow is a named range")
	}
}
