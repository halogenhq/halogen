package form

import (
	"context"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/messages"
)

var wallLayouts = []string{"2006-01-02T15:04:05", "2006-01-02T15:04"}

var clockLayouts = []string{"15:04:05", "15:04"}

type moment struct {
	day     date.Date
	clock   time.Time
	hasDay  bool
	hasTime bool
}

func momentOf(value any, zone *time.Location) (moment, bool) {
	switch v := value.(type) {
	case *time.Time:
		if v == nil {
			return moment{}, false
		}
		return momentOf(*v, zone)
	case *date.Date:
		if v == nil {
			return moment{}, false
		}
		return momentOf(*v, zone)
	case *string:
		if v == nil {
			return moment{}, false
		}
		return momentOf(*v, zone)
	case time.Time:
		at := v.In(zone)
		return moment{day: date.Of(at), clock: at, hasDay: true, hasTime: true}, true
	case date.Date:
		return moment{day: v, hasDay: true}, true
	case string:
		for _, layout := range wallLayouts {
			if at, err := time.Parse(layout, v); err == nil {
				return moment{day: date.Of(at), clock: at, hasDay: true, hasTime: true}, true
			}
		}
		for _, layout := range clockLayouts {
			if at, err := time.Parse(layout, v); err == nil {
				return moment{clock: at, hasTime: true}, true
			}
		}
		if day, err := date.Parse(v); err == nil {
			return moment{day: day, hasDay: true}, true
		}
	}

	return moment{}, false
}

// A day is its midnight.
func comparedMoment(value any, isDay bool) (time.Time, bool) {
	at, ok := momentOf(value, time.UTC)
	if !ok || !at.hasDay {
		return time.Time{}, false
	}
	if isDay || !at.hasTime {
		return at.day.In(time.UTC), true
	}

	return at.clock, true
}

func checkMinutesStep(step int) error {
	if step < 1 || step > 59 {
		return fmt.Errorf("the picker's minutes step is %d, which isn't from 1 to 59", step)
	}

	return nil
}

type onMinutes struct {
	step int
	zone *time.Location
}

// Validate fails on a time off the step, or between two minutes.
func (r onMinutes) Validate(ctx context.Context, field validation.Field) error {
	at, ok := momentOf(field.Value, zoneOf(ctx, r.zone))
	if !ok || !at.hasTime {
		return nil
	}
	if at.clock.Minute()%r.step != 0 {
		return &validation.Failure{
			Rule:    "multiple_of",
			Message: messages.Message(ctx, "validation.step.minutes"),
			Replace: map[string]string{"step": strconv.Itoa(r.step)},
		}
	}
	if at.clock.Second() != 0 || at.clock.Nanosecond() != 0 {
		return &validation.Failure{Rule: "multiple_of", Message: messages.Message(ctx, "validation.whole_minutes")}
	}

	return nil
}

type dateBound struct {
	day  date.Date
	max  bool
	zone *time.Location
}

// Validate fails on a date past the bound.
func (r dateBound) Validate(ctx context.Context, field validation.Field) error {
	at, ok := momentOf(field.Value, r.zone)
	if !ok || !at.hasDay {
		return nil
	}
	if r.max && at.day.After(r.day) {
		return &validation.Failure{Rule: "before_or_equal", Message: messages.Message(ctx, "validation.before_or_equal"), Replace: map[string]string{"date": r.day.String()}}
	}
	if !r.max && at.day.Before(r.day) {
		return &validation.Failure{Rule: "after_or_equal", Message: messages.Message(ctx, "validation.after_or_equal"), Replace: map[string]string{"date": r.day.String()}}
	}

	return nil
}

type unavailable struct {
	days []date.Date
	zone *time.Location
}

// Validate fails on a disabled date.
func (r unavailable) Validate(ctx context.Context, field validation.Field) error {
	at, ok := momentOf(field.Value, zoneOf(ctx, r.zone))
	if !ok || !at.hasDay {
		return nil
	}
	for _, day := range r.days {
		if day == at.day {
			return &validation.Failure{
				Rule:    "disabled_dates",
				Message: messages.Message(ctx, "validation.date_pickable"),
				Replace: map[string]string{"date": day.String()},
			}
		}
	}

	return nil
}

func zoneOf(ctx context.Context, zone *time.Location) *time.Location {
	if zone == nil {
		return i18n.Timezone(ctx)
	}

	return zone
}
