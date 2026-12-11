package form

import (
	"context"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
)

// wallLayouts are the layouts of a wall time on the wire, a date and a time
// of day with no zone, with seconds and without.
var wallLayouts = []string{"2006-01-02T15:04:05", "2006-01-02T15:04"}

// clockLayouts are the layouts of a time of day on the wire.
var clockLayouts = []string{"15:04:05", "15:04"}

// moment is a picker's value read for its rules: its date, and its time of
// day when it has one.
type moment struct {
	day     date.Date
	clock   time.Time
	hasDay  bool
	hasTime bool
}

// momentOf reads value, a picker's value as the request bound it: an
// instant in zone, a date, a wall time, or a time of day.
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

// steps are a picker's steps of the hours, the minutes and the seconds, zero
// for none.
type steps struct {
	hours, minutes, seconds int
}

// set sets the step of unit, which must be from 1 to max.
func (s *steps) set(step *int, unit string, value, max int) error {
	if value < 1 || value > max {
		return fmt.Errorf("the picker's %s step is %d, which isn't from 1 to %d", unit, value, max)
	}
	*step = value

	return nil
}

// isSet reports whether any step is set.
func (s steps) isSet() bool {
	return s.hours > 0 || s.minutes > 0 || s.seconds > 0
}

// showsSeconds reports whether a picker with the steps shows seconds, as it
// does without steps unless withoutSeconds: steps of the hours or the minutes
// alone pick whole minutes.
func (s steps) showsSeconds(withoutSeconds bool) bool {
	if s.seconds > 0 {
		return true
	}

	return !s.isSet() && !withoutSeconds
}

// onSteps is the rule that a picker's time falls on its steps, in zone, or
// else in the request's time zone.
type onSteps struct {
	steps steps
	zone  *time.Location
}

// Validate fails on a time off a step, naming the first unit off it.
func (r onSteps) Validate(ctx context.Context, field validation.Field) error {
	at, ok := momentOf(field.Value, zoneOf(ctx, r.zone))
	if !ok || !at.hasTime {
		return nil
	}
	seconds := r.steps.seconds
	if seconds == 0 && (r.steps.hours > 0 || r.steps.minutes > 0) {
		seconds = 60
	}
	for _, unit := range []struct {
		name  string
		step  int
		value int
	}{
		{"hours", r.steps.hours, at.clock.Hour()},
		{"minutes", r.steps.minutes, at.clock.Minute()},
		{"seconds", seconds, at.clock.Second()},
	} {
		if unit.step == 0 || (unit.value%unit.step == 0 && (unit.name != "seconds" || at.clock.Nanosecond() == 0)) {
			continue
		}
		if unit.name == "seconds" && unit.step == 60 {
			return &validation.Failure{Rule: "multiple_of", Message: "The :attribute field must be a time in whole minutes."}
		}
		return &validation.Failure{
			Rule:    "multiple_of",
			Message: "The :attribute field's :unit must be a multiple of :step.",
			Replace: map[string]string{"unit": unit.name, "step": strconv.Itoa(unit.step)},
		}
	}

	return nil
}

// dateBound is the rule that a picker's date is on or after min, or on or
// before max, its date being an instant's in zone.
type dateBound struct {
	day  date.Date
	max  bool
	zone *time.Location
}

// Validate fails on a date past the bound.
func (r dateBound) Validate(_ context.Context, field validation.Field) error {
	at, ok := momentOf(field.Value, r.zone)
	if !ok || !at.hasDay {
		return nil
	}
	if r.max && at.day.After(r.day) {
		return &validation.Failure{Rule: "before_or_equal", Message: "The :attribute field must be a date before or equal to :date.", Replace: map[string]string{"date": r.day.String()}}
	}
	if !r.max && at.day.Before(r.day) {
		return &validation.Failure{Rule: "after_or_equal", Message: "The :attribute field must be a date after or equal to :date.", Replace: map[string]string{"date": r.day.String()}}
	}

	return nil
}

// unavailable is the rule that a picker's date is none of its disabled
// dates, its date being an instant's in zone, or else in the request's time
// zone.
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
				Message: "The :attribute field must be a date that can be picked, which :date isn't.",
				Replace: map[string]string{"date": day.String()},
			}
		}
	}

	return nil
}

// zoneOf returns zone, or the time zone of the request on ctx, which the
// panel's Timezone or TimezoneFunc chose, when zone is nil.
func zoneOf(ctx context.Context, zone *time.Location) *time.Location {
	if zone == nil {
		return i18n.Timezone(ctx)
	}

	return zone
}
