package form

import (
	"context"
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

	withoutTime    bool
	withoutSeconds bool
	timezone       string
	native         bool
	prefixIcon     schema.Icon
	suffixIcon     schema.Icon
	minDate        *date.Date
	maxDate        *date.Date
	firstDay       *time.Weekday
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
	d.withoutSeconds = true

	return d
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
	d.firstDay = &day

	return d
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (d *DateTimePicker) Default(value any) *DateTimePicker {
	d.setDefault(value)

	return d
}

func (d *DateTimePicker) bind(probe *bind.Probe) (schema.Component, bind.Input, error) {
	column, err := probe.Resolve(d.ptr)
	if err != nil {
		return schema.Component{}, bind.Input{}, err
	}
	calendar := valueType(column.Type) == reflect.TypeFor[date.Date]()
	if calendar && d.timezone != "" {
		return schema.Component{}, bind.Input{}, fmt.Errorf("the %s picker shows a date, which no time zone shifts: drop Timezone", column.Column)
	}
	own := []validation.Rule{rule.DateTime}
	if calendar {
		own = []validation.Rule{rule.Date}
	}
	own = append(own, d.bounds(calendar)...)
	resolved, err := d.resolve(probe, own...)
	if err != nil {
		return schema.Component{}, bind.Input{}, err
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
	if d.withoutSeconds && !d.withoutTime {
		picker.WithoutSeconds = new(true)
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
	component, err := schema.ComponentOf(schema.BuiltinComponent{DateTimePicker: picker})

	return component, resolved.input, err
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

// requestDayRule compares an instant with the first instant of day in the
// request's time zone, which each request may set apart.
type requestDayRule struct {
	day   date.Date
	check func(other any) rule.Check
}

func (r requestDayRule) Validate(ctx context.Context, field validation.Field) error {
	return r.check(r.day.In(i18n.Timezone(ctx))).Validate(ctx, field)
}
