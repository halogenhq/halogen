package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Moment is the type of a column that a [DateTimePicker] edits: an instant,
// a calendar date, or a pointer to one for a nullable column.
type Moment interface {
	time.Time | date.Date | *time.Time | *date.Date
}

// DateTimePicker is a field that picks a date and a time of day for an
// instant column, which the browser shows in the picker's time zone and
// sends back in UTC as RFC 3339, or a date alone for a date column.
type DateTimePicker struct {
	field[*DateTimePicker]

	withoutTime   bool
	seconds       *bool
	timezone      string
	native        bool
	prefixIcon    schema.Icon
	suffixIcon    schema.Icon
	minDate       *date.Date
	maxDate       *date.Date
	firstDay      *time.Weekday
	disabledDates []date.Date
	focusedDate   *date.Date
	keepOpen      bool
	wallTime      bool
	steps         steps
	relative      []relative
}

// NewDateTimePicker returns a picker of the date and time of the column of
// field, a pointer to a field of the probe that the resource's form function
// receives:
//
//	form.NewDateTimePicker(&p.PublishedAt).WithoutSeconds()
//
// A date.Date column picks a date alone.
func NewDateTimePicker[V Moment](field *V) *DateTimePicker {
	d := &DateTimePicker{}
	d.field = newField(d, field)
	if valueType(reflect.TypeFor[V]()) == reflect.TypeFor[date.Date]() {
		d.withoutTime = true
	}

	return d
}

// NewDatePicker returns a picker of the date alone, as Filament names it: on
// an instant column, the field writes midnight UTC of the chosen date, so
// that the date reads the same in every time zone.
func NewDatePicker[V Moment](field *V) *DateTimePicker {
	return NewDateTimePicker(field).WithoutTime()
}

// WithoutTime picks a date alone.
func (d *DateTimePicker) WithoutTime() *DateTimePicker {
	d.withoutTime = true

	return d
}

// WithoutSeconds picks hours and minutes alone.
func (d *DateTimePicker) WithoutSeconds() *DateTimePicker {
	d.seconds = new(false)

	return d
}

// Seconds picks the seconds too, even when the panel's FormDefaults leave
// them out, which they don't unless set.
func (d *DateTimePicker) Seconds() *DateTimePicker {
	d.seconds = new(true)

	return d
}

// followsSeconds reports whether the panel's FormDefaults decide whether the
// picker shows its seconds, as they do when neither the picker nor its
// steps say.
func (d *DateTimePicker) followsSeconds() bool {
	return !d.withoutTime && d.seconds == nil && !d.steps.isSet()
}

// Timezone shows the instant in the IANA time zone zone, such as
// "Asia/Ho_Chi_Minh", which the input names beside it, and reads MinDate and
// MaxDate there. The browser still sends the instant in UTC.
func (d *DateTimePicker) Timezone(zone string) *DateTimePicker {
	if _, err := time.LoadLocation(zone); err != nil || zone == "" || zone == "Local" {
		d.problems = append(d.problems, fmt.Errorf("%q isn't a time zone of the IANA database, such as \"Europe/Paris\"", zone))
	}
	d.timezone = zone

	return d
}

// Native shows the browser's own date and time input rather than the
// calendar.
func (d *DateTimePicker) Native() *DateTimePicker {
	d.native = true

	return d
}

// PrefixIcon shows an icon before the input.
func (d *DateTimePicker) PrefixIcon(icon schema.Icon) *DateTimePicker {
	d.prefixIcon = icon

	return d
}

// SuffixIcon shows an icon after the input.
func (d *DateTimePicker) SuffixIcon(icon schema.Icon) *DateTimePicker {
	d.suffixIcon = icon

	return d
}

// MinDate rejects dates before day, which the calendar doesn't offer
// either. An instant's date is its date in the picker's time zone, or else
// in the panel's, and in UTC for a picker of the date alone.
func (d *DateTimePicker) MinDate(day date.Date) *DateTimePicker {
	d.minDate = &day

	return d
}

// MaxDate rejects dates after day, as MinDate rejects dates before it.
func (d *DateTimePicker) MaxDate(day date.Date) *DateTimePicker {
	d.maxDate = &day

	return d
}

// FirstDayOfWeek starts the calendar's weeks on day rather than on the day
// that the user's locale starts them.
func (d *DateTimePicker) FirstDayOfWeek(day time.Weekday) *DateTimePicker {
	if day < time.Sunday || day > time.Saturday {
		d.problems = append(d.problems, fmt.Errorf("the first day of the week must be from 0 to 6, got %d", day))
	}
	d.firstDay = &day

	return d
}

// DisabledDates refuses days, which the calendar shows but doesn't let the
// user pick. An instant's date is its date in the picker's time zone.
func (d *DateTimePicker) DisabledDates(days ...date.Date) *DateTimePicker {
	d.disabledDates = append(d.disabledDates, days...)

	return d
}

// DefaultFocusedDate opens the calendar on day while the input is empty,
// rather than on today.
func (d *DateTimePicker) DefaultFocusedDate(day date.Date) *DateTimePicker {
	d.focusedDate = &day

	return d
}

// WithoutClosingOnDateSelection keeps the calendar open when the user picks
// a date, as for a time to pick next.
func (d *DateTimePicker) WithoutClosingOnDateSelection() *DateTimePicker {
	d.keepOpen = true

	return d
}

// WithoutTimezone picks a wall time, a date and a time of day that no time
// zone shifts, such as a party at 19:30 wherever it takes place: the browser
// sends it as 2026-11-02T19:30:00, and the column holds it as that time in
// UTC.
func (d *DateTimePicker) WithoutTimezone() *DateTimePicker {
	d.wallTime = true

	return d
}

// HoursStep makes the time's hour a multiple of step, from 1 to 23, on
// whole minutes, which the panel checks too.
func (d *DateTimePicker) HoursStep(step int) *DateTimePicker {
	if err := d.steps.set(&d.steps.hours, "hours", step, 23); err != nil {
		d.problems = append(d.problems, err)
	}

	return d
}

// MinutesStep makes the time's minute a multiple of step, from 1 to 59, on
// whole minutes, which the panel checks too.
func (d *DateTimePicker) MinutesStep(step int) *DateTimePicker {
	if err := d.steps.set(&d.steps.minutes, "minutes", step, 59); err != nil {
		d.problems = append(d.problems, err)
	}

	return d
}

// SecondsStep makes the time's second a multiple of step, from 1 to 59,
// which the panel checks too, and shows the seconds.
func (d *DateTimePicker) SecondsStep(step int) *DateTimePicker {
	if err := d.steps.set(&d.steps.seconds, "seconds", step, 59); err != nil {
		d.problems = append(d.problems, err)
	}

	return d
}

// AfterDate requires a value after date, read when the form validates:
// RelativeDateToday takes a later day, and RelativeDateNow a later moment:
//
//	form.NewDateTimePicker(&i.SendsAt).AfterDate(form.RelativeDateNow)
//
// Today is today in the picker's Timezone, or else in the request's, and a
// wall time compares with the time it is there now.
func (d *DateTimePicker) AfterDate(date RelativeDate) *DateTimePicker {
	d.relative = append(d.relative, relative{after: true, date: date})

	return d
}

// BeforeDate requires a value before date, as AfterDate requires one after
// it.
func (d *DateTimePicker) BeforeDate(date RelativeDate) *DateTimePicker {
	d.relative = append(d.relative, relative{date: date})

	return d
}

// After requires a moment after other's field's, a picker of the same form
// over the same kind of moment:
//
//	form.NewDateTimePicker(&e.EndsAt).After(&e.StartsAt)
func (d *DateTimePicker) After[V Moment](other *V) *DateTimePicker {
	return d.datedWith(other, rule.After)
}

// AfterOrEqual requires a moment after or equal to other's field's.
func (d *DateTimePicker) AfterOrEqual[V Moment](other *V) *DateTimePicker {
	return d.datedWith(other, rule.AfterOrEqual)
}

// Before requires a moment before other's field's.
func (d *DateTimePicker) Before[V Moment](other *V) *DateTimePicker {
	return d.datedWith(other, rule.Before)
}

// BeforeOrEqual requires a moment before or equal to other's field's.
func (d *DateTimePicker) BeforeOrEqual[V Moment](other *V) *DateTimePicker {
	return d.datedWith(other, rule.BeforeOrEqual)
}

// datedWith adds the rule that compare gives over other's field once other
// resolves to its column.
func (d *DateTimePicker) datedWith(other any, compare func(other any) rule.Check) *DateTimePicker {
	d.columnRules = append(d.columnRules, func(probe *bind.Probe) (validation.Rule, error) {
		column, err := probe.Resolve(other)
		if err != nil {
			return nil, err
		}
		return compare(other).ResolveField(func(any) string { return column.Column }), nil
	})

	return d
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (d *DateTimePicker) Default(value any) *DateTimePicker {
	d.setDefault(value)

	return d
}

func (d *DateTimePicker) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(d.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	calendar := valueType(column.Type) == reflect.TypeFor[date.Date]()
	if calendar && d.timezone != "" {
		return schema.Component{}, nil, fmt.Errorf("the %s picker shows a date, which no time zone shifts: drop Timezone", column.Column)
	}
	if d.wallTime && (calendar || d.timezone != "") {
		return schema.Component{}, nil, fmt.Errorf("the %s picker shows a wall time, which no time zone shifts: drop Timezone, and keep WithoutTimezone for an instant column", column.Column)
	}
	// An instant shows in the picker's time zone, or else in the request's,
	// and a date or a wall time in none.
	var zone *time.Location
	switch {
	case d.timezone != "":
		if location, err := time.LoadLocation(d.timezone); err == nil {
			zone = location
		}
	case calendar || d.wallTime || d.withoutTime:
		zone = time.UTC
	}
	own := []validation.Rule{rule.DateTime}
	switch {
	case calendar:
		own = []validation.Rule{rule.Date}
	case d.wallTime:
		own = []validation.Rule{rule.DateFormat(wallLayouts...)}
	}
	if d.wallTime {
		if d.minDate != nil {
			own = append(own, dateBound{day: *d.minDate, zone: time.UTC})
		}
		if d.maxDate != nil {
			own = append(own, dateBound{day: *d.maxDate, max: true, zone: time.UTC})
		}
	} else {
		own = append(own, d.bounds(calendar)...)
	}
	if len(d.disabledDates) > 0 {
		own = append(own, unavailable{days: d.disabledDates, zone: zone})
	}
	if d.steps.isSet() && !d.withoutTime {
		own = append(own, onSteps{steps: d.steps, zone: zone})
	}
	var shown *time.Location
	if d.timezone != "" {
		shown = zone
	}
	for _, relative := range d.relative {
		relative.read, relative.shown = zone, shown
		relative.day, relative.wall = calendar || d.withoutTime, d.wallTime
		own = append(own, relative)
	}
	resolved, err := d.resolve(probe, own...)
	if err != nil {
		return schema.Component{}, nil, err
	}
	picker := &schema.DateTimePicker{
		FieldBase:  resolved.base,
		InputWidth: "10rem",
		PrefixIcon: d.prefixIcon,
		SuffixIcon: d.suffixIcon,
	}
	// A date fits 10rem with the calendar's trigger, and a suffix icon takes
	// 1rem more.
	if d.suffixIcon != "" {
		picker.InputWidth = "11rem"
	}
	if d.withoutTime {
		picker.WithoutTime = new(true)
	}
	if !d.withoutTime && !d.steps.showsSeconds(d.seconds != nil && !*d.seconds) {
		picker.WithoutSeconds = new(true)
	}
	if d.wallTime {
		picker.WithoutTimezone = new(true)
	}
	for value, step := range map[**int]int{&picker.HoursStep: d.steps.hours, &picker.MinutesStep: d.steps.minutes, &picker.SecondsStep: d.steps.seconds} {
		if step > 0 {
			*value = new(step)
		}
	}
	for _, day := range d.disabledDates {
		picker.DisabledDates = append(picker.DisabledDates, day.String())
	}
	if d.focusedDate != nil {
		picker.DefaultFocusedDate = new(d.focusedDate.String())
	}
	if d.keepOpen {
		picker.WithoutClosingOnDateSelection = new(true)
	}
	if d.native {
		picker.Native = new(true)
	}
	if d.timezone != "" {
		picker.Timezone = new(d.timezone)
	}
	if d.minDate != nil {
		picker.MinDate = new(d.minDate.String())
	}
	if d.maxDate != nil {
		picker.MaxDate = new(d.maxDate.String())
	}
	if d.firstDay != nil {
		picker.FirstDayOfWeek = new(int(*d.firstDay))
	}
	input := resolved.input
	if d.wallTime {
		input.Wire = reflect.TypeFor[string]()
		if isNullable(column.Type) {
			input.Wire = reflect.TypeFor[*string]()
		}
		input.Dehydrate = dehydrateWallTime
		input.Format = formatWallTime
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{DateTimePicker: picker})

	return component, []bind.Input{input}, err
}

// dehydrateWallTime writes a wall time, as the browser sends it, to an
// instant column as that time in UTC.
func dehydrateWallTime(wire, column reflect.Value) error {
	if wire.Kind() == reflect.Pointer {
		if wire.IsNil() {
			column.SetZero()
			return nil
		}
		wire = wire.Elem()
	}
	at, ok := momentOf(wire.String(), time.UTC)
	if !ok || !at.hasDay || !at.hasTime {
		return fmt.Errorf("%q isn't a wall time", wire.String())
	}
	value := reflect.ValueOf(at.clock)
	if column.Kind() == reflect.Pointer {
		column.Set(reflect.New(column.Type().Elem()))
		column = column.Elem()
	}
	column.Set(value)

	return nil
}

// formatWallTime writes an instant column's value, UTC, as the wall time
// that the picker shows.
func formatWallTime(stored jsontext.Value) (jsontext.Value, error) {
	var at *time.Time
	if len(stored) == 0 {
		return nil, nil
	}
	if err := json.Unmarshal(stored, &at); err != nil || at == nil {
		return stored, err
	}

	return json.Marshal(at.UTC().Format(wallLayouts[0]))
}

// bounds returns the rules of MinDate and MaxDate: on dates, the days
// themselves, and on instants, the first instant of the minimum's day and of
// the day after the maximum's, in the picker's time zone, or else in the
// request's, which the panel's Timezone or TimezoneFunc chose.
func (d *DateTimePicker) bounds(calendar bool) []validation.Rule {
	var rules []validation.Rule
	zone := time.UTC
	if d.timezone != "" && !d.withoutTime {
		if location, err := time.LoadLocation(d.timezone); err == nil {
			zone = location
		}
	}
	shown := !calendar && !d.withoutTime && d.timezone == ""
	if d.minDate != nil {
		switch {
		case calendar:
			rules = append(rules, rule.AfterOrEqual(*d.minDate))
		case shown:
			rules = append(rules, requestDayRule{day: *d.minDate, check: rule.AfterOrEqual})
		default:
			rules = append(rules, rule.AfterOrEqual(d.minDate.In(zone)))
		}
	}
	if d.maxDate != nil {
		switch {
		case calendar:
			rules = append(rules, rule.BeforeOrEqual(*d.maxDate))
		case shown:
			rules = append(rules, requestDayRule{day: d.maxDate.AddDays(1), check: rule.Before})
		default:
			rules = append(rules, rule.Before(d.maxDate.AddDays(1).In(zone)))
		}
	}

	return rules
}

// RelativeDate is a moment that a picker's AfterDate and BeforeDate compare
// its value with as the form validates it.
type RelativeDate int

const (
	// RelativeDateToday is today: a value after it is on a later day, and one
	// before it on an earlier day.
	RelativeDateToday RelativeDate = iota + 1
	// RelativeDateNow is the current moment, as Laravel's after:now reads it:
	// a value after it is a moment to come, and a date is its midnight.
	RelativeDateNow
)

// relative is the rule of a picker's AfterDate or BeforeDate. Laravel for
// Go's AfterToday reads today in UTC and has no rule for the current
// moment, so it reads the application's clock itself, in the zone that the
// picker shows. A value that is no moment is left for the picker's other
// rules.
type relative struct {
	after bool
	date  RelativeDate
	// read is the zone that the value is read in, nil for the request's,
	// and shown the zone whose today and now it compares with, nil for the
	// request's.
	read, shown *time.Location
	// day is whether the picker picks a date alone, and wall whether it
	// picks a wall time.
	day, wall bool
}

// Validate fails on a value on the wrong side of the rule's date.
func (r relative) Validate(ctx context.Context, field validation.Field) error {
	at, ok := momentOf(field.Value, zoneOf(ctx, r.read))
	if !ok || !at.hasDay {
		return nil
	}
	now := date.Now(ctx)
	here := now.In(zoneOf(ctx, r.shown))
	today := date.Of(here)
	var order int
	switch {
	case r.day || !at.hasTime:
		order = compareDays(at.day, today)
		// A day's midnight is never now: today's has passed, and a later
		// day's is to come.
		if r.date == RelativeDateNow && order == 0 {
			order = -1
		}
	case r.date == RelativeDateToday && r.wall:
		order = compareDays(at.day, today)
	case r.date == RelativeDateToday:
		order = compareDays(date.Of(at.clock.In(zoneOf(ctx, r.shown))), today)
	case r.wall:
		order = at.clock.Compare(time.Date(here.Year(), here.Month(), here.Day(), here.Hour(), here.Minute(), here.Second(), here.Nanosecond(), time.UTC))
	default:
		order = at.clock.Compare(now)
	}
	if (r.after && order > 0) || (!r.after && order < 0) {
		return nil
	}
	name, message := RuleKindAfterDate, "The :attribute field must be a date after :date."
	if !r.after {
		name, message = RuleKindBeforeDate, "The :attribute field must be a date before :date."
	}
	words := "today"
	if r.date == RelativeDateNow {
		words = "now"
	}

	return &validation.Failure{Rule: string(name), Message: message, Replace: map[string]string{"date": words}}
}

// compareDays returns -1, 0 or 1 as a is before, on or after b.
func compareDays(a, b date.Date) int {
	switch {
	case a.Before(b):
		return -1
	case a.After(b):
		return 1
	}

	return 0
}

// requestDayRule compares an instant with the first instant of day in the
// request's time zone, which each request may set apart.
type requestDayRule struct {
	day   date.Date
	check func(other any) rule.Check
}

func (r requestDayRule) Validate(ctx context.Context, field validation.Field) error {
	return r.check(r.day.In(i18n.Timezone(ctx))).Validate(ctx, field)
}
