package rows

import (
	"archive/zip"
	"encoding/json/v2"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/schema"
)

// TestARangeComparesWithTheSpanBeforeIt runs every case of
// conformance/vectors/stat-ranges.json, which every language passes.
func TestARangeComparesWithTheSpanBeforeIt(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/stat-ranges.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Now      time.Time        `json:"now"`
			Timezone string           `json:"timezone"`
			Range    schema.StatRange `json:"range"`
			Previous [2]time.Time     `json:"previous"`
			Current  [2]time.Time     `json:"current"`
			Days     int              `json:"days"`
		} `json:"cases"`
		Between []struct {
			Now      time.Time    `json:"now"`
			Timezone string       `json:"timezone"`
			From     date.Date    `json:"from"`
			To       date.Date    `json:"to"`
			Previous [2]time.Time `json:"previous"`
			Current  [2]time.Time `json:"current"`
			Days     int          `json:"days"`
		} `json:"between"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 || len(vectors.Between) == 0 {
		t.Fatal("no range cases")
	}
	for _, c := range vectors.Cases {
		zone, err := time.LoadLocation(c.Timezone)
		if err != nil {
			t.Fatal(err)
		}
		spans, err := Spans(c.Range, c.Now.In(zone))
		if err != nil {
			t.Fatalf("%s at %s: %v", c.Range, c.Now, err)
		}
		if !spans.Previous[0].Equal(c.Previous[0]) || !spans.Previous[1].Equal(c.Previous[1]) || !spans.Current[0].Equal(c.Current[0]) || !spans.Current[1].Equal(c.Current[1]) || spans.Days != c.Days {
			t.Errorf("%s at %s in %s covers %v after %v over %d days, want %v after %v over %d", c.Range, c.Now, c.Timezone, spans.Current, spans.Previous, spans.Days, c.Current, c.Previous, c.Days)
		}
	}
	for _, c := range vectors.Between {
		zone, err := time.LoadLocation(c.Timezone)
		if err != nil {
			t.Fatal(err)
		}
		spans := SpansBetween(c.From, c.To, c.Now.In(zone))
		if !spans.Previous[0].Equal(c.Previous[0]) || !spans.Previous[1].Equal(c.Previous[1]) || !spans.Current[0].Equal(c.Current[0]) || !spans.Current[1].Equal(c.Current[1]) || spans.Days != c.Days {
			t.Errorf("%s to %s at %s in %s covers %v after %v over %d days, want %v after %v over %d", c.From, c.To, c.Now, c.Timezone, spans.Current, spans.Previous, spans.Days, c.Current, c.Previous, c.Days)
		}
	}
	if _, err := Spans("07d", time.Now()); err == nil {
		t.Error("07d reads as a range")
	}
}

// TestADecimalAverageRoundsATieAwayFromZero runs every case of
// conformance/vectors/averages.json, which every language passes.
func TestADecimalAverageRoundsATieAwayFromZero(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/averages.json")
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
		got := DecimalAverage(&sum, c.Count)
		if got == nil || got.String() != c.Average {
			t.Errorf("%s over %d averages %v, not %s", c.Sum, c.Count, got, c.Average)
		}
	}
	if got := DecimalAverage(nil, 0); got != nil {
		t.Errorf("no value averages %v, not nothing", got)
	}
}

func newYork(t *testing.T) *time.Location {
	t.Helper()
	zone, err := time.LoadLocation("America/New_York")
	if err != nil {
		t.Fatal(err)
	}

	return zone
}

func TestAWeeklyTrendStartsOnMondayFillsEmptyWeeksAndMarksTheCurrentOnePartial(t *testing.T) {
	calendar := Calendar{Interval: schema.IntervalWeek, WeekStart: time.Monday}
	span := calendar.Last(time.Date(2026, time.December, 2, 15, 0, 0, 0, time.UTC), 3)
	from, to := span.Bounds(false)
	if want := time.Date(2026, time.November, 16, 0, 0, 0, 0, time.UTC); from != want {
		t.Fatalf("the trend starts on %s, not %s", from, want)
	}
	if want := time.Date(2026, time.December, 7, 0, 0, 0, 0, time.UTC); to != want {
		t.Fatalf("the trend ends before %s, not %s", to, want)
	}
	days := []bucket{
		{start: time.Date(2026, time.November, 17, 0, 0, 0, 0, time.UTC), value: numeric.FromInt(2)},
		{start: time.Date(2026, time.November, 19, 0, 0, 0, 0, time.UTC), value: numeric.FromInt(1)},
		{start: time.Date(2026, time.December, 1, 0, 0, 0, 0, time.UTC), value: numeric.FromInt(4)},
	}
	points := span.fill(Aggregate{Function: FunctionCount}, days, false)
	want := []Point{
		{Start: time.Date(2026, time.November, 16, 0, 0, 0, 0, time.UTC), Aggregate: 3},
		{Start: time.Date(2026, time.November, 23, 0, 0, 0, 0, time.UTC)},
		{Start: time.Date(2026, time.November, 30, 0, 0, 0, 0, time.UTC), Aggregate: 4, Partial: true},
	}
	if len(points) != len(want) {
		t.Fatalf("the trend has %d weeks, not %d", len(points), len(want))
	}
	for i, point := range points {
		if !point.Start.Equal(want[i].Start) || point.Aggregate != want[i].Aggregate || point.Partial != want[i].Partial {
			t.Errorf("week %d is %+v, not %+v", i, point, want[i])
		}
	}
}

func TestAColumnOfMomentsShiftsByTheOffsetOfEachStretch(t *testing.T) {
	zone := newYork(t)
	now := time.Date(2026, time.November, 20, 15, 0, 0, 0, time.UTC)
	stretches := Calendar{Interval: schema.IntervalMonth}.Last(now.In(zone), 2).stretches()
	want := []dialect.Stretch{
		{Until: time.Date(2026, time.November, 1, 6, 0, 0, 0, time.UTC), Offset: -4 * 3600},
		{Until: time.Date(2026, time.December, 1, 5, 0, 0, 0, time.UTC), Offset: -5 * 3600},
	}
	if !slices.Equal(stretches, want) {
		t.Errorf("the stretches are %v, not %v", stretches, want)
	}
	// New York's hours are UTC's, and a clock that keeps to UTC shifts nothing.
	if hours := (Calendar{Interval: schema.IntervalHour}).Last(now.In(zone), 48).stretches(); hours != nil {
		t.Errorf("the hours shift by %v", hours)
	}
}

// goZone returns a zone of the data that Go ships, whose rule gives the changes
// of the clocks that a system's data lists one by one.
func goZone(t *testing.T, name string) *time.Location {
	t.Helper()
	root, err := exec.Command("go", "env", "GOROOT").Output()
	if err != nil {
		t.Fatal(err)
	}
	zones, err := zip.OpenReader(filepath.Join(strings.TrimSpace(string(root)), "lib", "time", "zoneinfo.zip"))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = zones.Close() }()
	data, err := fs.ReadFile(zones, name)
	if err != nil {
		t.Fatal(err)
	}
	zone, err := time.LoadLocationFromTZData(name, data)
	if err != nil {
		t.Fatal(err)
	}

	return zone
}

func TestAYearlyTrendPassesTheEndOfALeapYear(t *testing.T) {
	now := time.Date(2025, time.June, 15, 12, 0, 0, 0, time.UTC).In(goZone(t, "Europe/Paris"))
	done := make(chan []dialect.Stretch, 1)
	go func() { done <- Calendar{Interval: schema.IntervalYear}.Last(now, 2).stretches() }()
	select {
	case stretches := <-done:
		want := []dialect.Stretch{
			{Until: time.Date(2024, time.March, 31, 1, 0, 0, 0, time.UTC), Offset: 3600},
			{Until: time.Date(2024, time.October, 27, 1, 0, 0, 0, time.UTC), Offset: 2 * 3600},
			{Until: time.Date(2025, time.March, 30, 1, 0, 0, 0, time.UTC), Offset: 3600},
			{Until: time.Date(2025, time.October, 26, 1, 0, 0, 0, time.UTC), Offset: 2 * 3600},
			{Until: time.Date(2025, time.December, 31, 23, 0, 0, 0, time.UTC), Offset: 3600},
		}
		if !slices.Equal(stretches, want) {
			t.Errorf("the stretches are %v, not %v", stretches, want)
		}
	case <-time.After(10 * time.Second):
		t.Fatal("the trend never ends")
	}
}

func TestAColumnOfDaysKeepsItsOwn(t *testing.T) {
	zone := newYork(t)
	span := Calendar{Interval: schema.IntervalDay}.Last(time.Date(2026, time.December, 1, 3, 0, 0, 0, time.UTC).In(zone), 2)
	from, to := span.Bounds(true)
	if from != (date.Date{Year: 2026, Month: time.November, Day: 29}) || to != (date.Date{Year: 2026, Month: time.December, Day: 1}) {
		t.Errorf("the days go from %v to %v", from, to)
	}
	points := span.fill(Aggregate{Function: FunctionCount}, []bucket{{start: time.Date(2026, time.November, 30, 0, 0, 0, 0, time.UTC), value: numeric.FromInt(3)}}, true)
	if len(points) != 2 || points[0].Aggregate != 0 || points[1].Aggregate != 3 || points[1].Start.Format(time.DateOnly) != "2026-11-30" || !points[1].Partial {
		t.Errorf("the points are %+v", points)
	}
	if span.shifts(true) != nil {
		t.Error("a column of days shifts")
	}
}

func TestAColumnOfDaysStartsARangeOnTheFirstDayThatStartsWithinIt(t *testing.T) {
	for at, want := range map[string]date.Date{
		"2026-12-01T05:00:00Z": {Year: 2026, Month: time.December, Day: 1},
		"2026-12-01T05:00:01Z": {Year: 2026, Month: time.December, Day: 2},
		"2026-12-01T04:59:59Z": {Year: 2026, Month: time.December, Day: 1},
	} {
		moment, err := time.Parse(time.RFC3339, at)
		if err != nil {
			t.Fatal(err)
		}
		if got := FirstDay(moment, newYork(t)); got != want {
			t.Errorf("the first day from %s is %v, not %v", at, got, want)
		}
	}
}

func TestAnAverageOfWeeksDaysWeighsEachDayByItsRows(t *testing.T) {
	got := combine(Aggregate{Function: FunctionAvg}, []bucket{{value: numeric.FromInt(10), count: 1}, {value: numeric.FromInt(4), count: 3}})
	if got != 5.5 {
		t.Errorf("the week's average is %v, not 5.5", got)
	}
}

func TestAnExactAverageOfWeeksDaysDividesTheirSumsTotal(t *testing.T) {
	average := Aggregate{Function: FunctionAvg, Kind: KindDecimal}
	got := combine(average, []bucket{{value: numeric.MustParse("10.00"), count: 2}, {value: numeric.MustParse("0.05"), count: 2}})
	if got != 2.51 {
		t.Errorf("the week's average is %v, not 2.51, 10.05 / 4 at the totals' scale", got)
	}
}

func TestTheLeastAndTheMostLeaveOutThePartsWithoutAValue(t *testing.T) {
	least, most := Aggregate{Function: FunctionMin}, Aggregate{Function: FunctionMax}
	none := bucket{value: numeric.FromInt(0)}
	if got := combine(least, []bucket{none, {value: numeric.FromInt(3), count: 2}}); got != 3 {
		t.Errorf("the least is %v, not 3", got)
	}
	if got := combine(most, []bucket{none, {value: numeric.FromInt(-4), count: 1}}); got != -4 {
		t.Errorf("the most is %v, not -4", got)
	}
	for _, aggregate := range []Aggregate{least, most} {
		if got := combine(aggregate, []bucket{none, none}); got != 0 {
			t.Errorf("no value gives %v, not 0", got)
		}
		if other := Other(aggregate, []KeyGroup{{value: numeric.FromInt(0)}}); other != nil {
			t.Errorf("no value gives an Other of %v", *other)
		}
	}
}

func row(key *string, value int64) groupRow {
	sum := numeric.FromInt(value)

	return groupRow{Key: key, Value: &sum, Count: value}
}

func TestAPartitionHasAGroupForEachOptionInItsOrderAndZeroWhereNoRowHoldsIt(t *testing.T) {
	named := []Named{{Value: "subscribed", Label: "Subscribed"}, {Value: "pending", Label: "Pending"}, {Value: "bounced", Label: "Bounced"}}
	got := arranged(Aggregate{Function: FunctionCount}, []groupRow{row(new("pending"), 4), row(new("subscribed"), 9)}, named, false)
	if want := []float64{9, 4, 0}; !equal(got.Values, want) || got.Other != nil {
		t.Errorf("the groups are %v with %v other, not %v", got.Values, got.Other, want)
	}
}

func TestARowWithoutAValueOrOfAnUndeclaredOneCountsUnderOther(t *testing.T) {
	named := []Named{{Value: "subscribed", Label: "Subscribed"}}
	got := arranged(Aggregate{Function: FunctionCount}, []groupRow{row(new("subscribed"), 2), row(nil, 3), row(new("archived"), 5)}, named, false)
	if !equal(got.Values, []float64{2}) || got.Other == nil || *got.Other != 8 {
		t.Errorf("the groups are %v with %v other, not [2] with 8", got.Values, got.Other)
	}
}

func TestTheValuesPastTheFirst49CountUnderOther(t *testing.T) {
	var named []Named
	var read []groupRow
	for i := range MaxGroups + 1 {
		value := strconv.Itoa(i)
		named = append(named, Named{Value: value, Label: value})
		read = append(read, row(new(value), 1))
	}
	got := arranged(Aggregate{Function: FunctionCount}, read, named, false)
	if len(got.Values) != MaxGroups-1 || got.Other == nil || *got.Other != 2 {
		t.Errorf("%d groups with %v other, not %d with 2", len(got.Values), got.Other, MaxGroups-1)
	}
}

func TestABooleanReadsTheDatabasesOneAndZeroAsTrueAndFalse(t *testing.T) {
	named := []Named{{Value: "true", Label: "Yes"}, {Value: "false", Label: "No"}}
	for _, keys := range [][2]string{{"1", "0"}, {"true", "false"}, {"t", "f"}} {
		got := arranged(Aggregate{Function: FunctionCount}, []groupRow{row(new(keys[1]), 6), row(new(keys[0]), 1)}, named, true)
		if !equal(got.Values, []float64{1, 6}) || got.Other != nil {
			t.Errorf("%v reads as %v with %v other, not [1 6]", keys, got.Values, got.Other)
		}
	}
}

func TestTheSmallestValueOfOtherIsTheLeastOfItsGroups(t *testing.T) {
	named := []Named{{Value: "a", Label: "A"}}
	got := arranged(Aggregate{Function: FunctionMin, Column: "rent"}, []groupRow{row(new("a"), 7), row(new("b"), 5), row(new("c"), 3)}, named, false)
	if !equal(got.Values, []float64{7}) || got.Other == nil || *got.Other != 3 {
		t.Errorf("the groups are %v with %v other, not [7] with 3", got.Values, got.Other)
	}
}

func equal(got, want []float64) bool {
	if len(got) != len(want) {
		return false
	}
	for i := range got {
		if got[i] != want[i] {
			return false
		}
	}

	return true
}

func keyGroup(key *string, count int64) KeyGroup {
	return KeyGroup{Key: key, value: numeric.FromInt(count), count: count}
}

func TestRelatedRecordsRankByValueThenKeyAndTheRestCountUnderOther(t *testing.T) {
	count := Aggregate{Function: FunctionCount}
	var groups []KeyGroup
	for key := 1; key <= 60; key++ {
		groups = append(groups, keyGroup(new(strconv.Itoa(key)), 1))
	}
	groups = append(groups, keyGroup(new("70"), 5), keyGroup(nil, 3))
	top, rest := Ranked(count, groups)
	if len(top) != MaxGroups-1 || *top[0].Key != "70" || *top[1].Key != "1" || *top[48].Key != "48" {
		t.Errorf("the keys rank as %v", keysOf(top))
	}
	if other := Other(count, rest); len(rest) != 13 || other == nil || *other != 15 {
		t.Errorf("%d groups under other, at %v, not 13 at 15", len(rest), other)
	}
	if Other(count, nil) != nil {
		t.Error("no rest shows an other")
	}
}

func keysOf(groups []KeyGroup) []string {
	keys := make([]string, len(groups))
	for i, group := range groups {
		keys[i] = *group.Key
	}

	return keys
}
