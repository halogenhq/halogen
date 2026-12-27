package table

import (
	"reflect"
	"slices"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/enums"
	"halogenhq.dev/halogen/schema"
)

func isDateRange(text string) bool {
	return slices.Contains(enums.Of(reflect.TypeFor[schema.DateRange]()), text)
}

// The first day of a named range and its last, as conformance/vectors/date-ranges.json has them.
func rangeEnds(named schema.DateRange, today date.Date, weekStart time.Weekday) (first, last end) {
	week := today.AddDays(-(int(today.Weekday()) - int(weekStart) + 7) % 7)
	month := date.Date{Year: today.Year, Month: today.Month, Day: 1}
	quarter := month.AddMonths(-(int(today.Month) - 1) % 3)
	year := date.Date{Year: today.Year, Month: time.January, Day: 1}
	days := func(from, until date.Date) (end, end) { return end{day: from}, end{day: until} }
	switch named {
	case schema.DateRangeToday:
		return days(today, today)
	case schema.DateRangeYesterday:
		return days(today.AddDays(-1), today.AddDays(-1))
	case schema.DateRangeLast7Days:
		return days(today.AddDays(-6), today)
	case schema.DateRangeLast30Days:
		return days(today.AddDays(-29), today)
	case schema.DateRangeNext7Days:
		return days(today, today.AddDays(6))
	case schema.DateRangeNext30Days:
		return days(today, today.AddDays(29))
	case schema.DateRangeThisWeek:
		return days(week, week.AddDays(6))
	case schema.DateRangeLastWeek:
		return days(week.AddDays(-7), week.AddDays(-1))
	case schema.DateRangeThisMonth:
		return days(month, month.AddMonths(1).AddDays(-1))
	case schema.DateRangeLastMonth:
		return days(month.AddMonths(-1), month.AddDays(-1))
	case schema.DateRangeThisQuarter:
		return days(quarter, quarter.AddMonths(3).AddDays(-1))
	case schema.DateRangeLastQuarter:
		return days(quarter.AddMonths(-3), quarter.AddDays(-1))
	case schema.DateRangeThisYear:
		return days(year, year.AddYears(1).AddDays(-1))
	case schema.DateRangeBeforeToday:
		return end{open: true}, end{day: today.AddDays(-1)}
	case schema.DateRangeAfterToday:
		return end{day: today.AddDays(1)}, end{open: true}
	}

	return end{open: true}, end{open: true}
}

// The constraint of a column to the ends, and false for two open ones.
func betweenEnds(column string, first, last end, days bool, zone *time.Location) (bind.Constraint, bool) {
	from, to := first.first(days, zone), last.last(days, zone)
	switch {
	case from != nil && to != nil:
		return bind.Constraint{Column: column, Op: bind.ConstraintBetween, Values: []any{from, to}}, true
	case from != nil:
		return bind.Constraint{Column: column, Op: bind.ConstraintGe, Values: []any{from}}, true
	case to != nil:
		return bind.Constraint{Column: column, Op: bind.ConstraintLe, Values: []any{to}}, true
	}

	return bind.Constraint{}, false
}
