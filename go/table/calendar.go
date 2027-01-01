package table

import (
	"errors"
	"fmt"
	"reflect"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Calendar is a layout that shows a table's records on the days that they
// take, by month, week, day or as an agenda, which the list offers beside its
// rows at ?layout=calendar. The list reads the records of the days that it
// shows alone, under its search, filters and tab:
//
//	table.New(...).Calendar(table.NewCalendar(&m.StartsAt).End(&m.EndsAt).Title(&m.Title))
//
// An instant shows in the panel's time zone. A record that the user moves to
// another time writes its start, and its end by as much, as the table's
// editable cells do, through the form's fields of the same names: PATCH
// {panel}/{resource}/{key}/columns/{start} checks the policy's Update, the
// fields' access and rules and the record's version, and the record goes back
// when the write fails. A time that the user selects opens the create page
// with the start and the end filled in.
type Calendar struct {
	site              callsite.Site
	start, end, title any
	color             schema.Color
	colorOf           func(record any) schema.Color
	colorModel        reflect.Type
	view              schema.CalendarView
	withoutMoves      bool
}

// NewCalendar returns a calendar of the records from the moment that start
// holds, a column of instants or of dates.
func NewCalendar[V any](start *V) *Calendar {
	return &Calendar{site: callsite.Here(), start: start}
}

// End shows each record until the moment that end holds, of the start's
// type or a pointer to it, which the user also changes by resizing the
// record: the moment itself, or the last day for a column of dates.
func (c *Calendar) End[V any](end *V) *Calendar {
	c.end = end

	return c
}

// Title names each record by title, in place of the resource's record
// title.
func (c *Calendar) Title[V any](title *V) *Calendar {
	c.title = title

	return c
}

// Color draws the records in color, in place of the panel's primary color.
func (c *Calendar) Color(color schema.Color) *Calendar {
	c.color = color

	return c
}

// ColorFunc draws each record in the color that color returns for it, or in the
// calendar's own for "":
//
//	table.NewCalendar(&m.StartsAt).ColorFunc(func(m *models.Meetup) schema.Color { return m.Kind.Color() })
//
// The list runs it on the server, for each record, and its rows keep their
// look. Nobody reads a color alone, so the title says what it does.
func (c *Calendar) ColorFunc[M any](color func(record *M) schema.Color) *Calendar {
	c.colorModel = reflect.TypeFor[M]()
	c.colorOf = func(record any) schema.Color { return color(rows.As[M](record)) }

	return c
}

// DefaultView opens the calendar on view, in place of the month.
func (c *Calendar) DefaultView(view schema.CalendarView) *Calendar {
	c.view = view

	return c
}

// WithoutMoves keeps each record at its time, which only its edit page then
// changes.
func (c *Calendar) WithoutMoves() *Calendar {
	c.withoutMoves = true

	return c
}

// Calendar offers a [Calendar] of the records beside the table's rows, which
// the user chooses from the View button.
func (t *Table) Calendar(calendar *Calendar) *Table {
	t.calendar = calendar

	return t
}

func (t *Table) bindCalendar(probe *bind.Probe, table *bind.Table) error {
	if t.calendar == nil {
		return nil
	}

	return t.calendar.site.At(t.calendar.bind(probe, table))
}

func (c *Calendar) bind(probe *bind.Probe, table *bind.Table) error {
	if table.Cursor {
		return errors.New("its Calendar shows every record of its days at once: remove CursorPaginate or InfiniteScroll, or the Calendar")
	}
	start, days, err := moment(probe, c.start)
	if err != nil {
		return err
	}
	if c.colorOf != nil && c.colorModel != probe.Type() {
		return fmt.Errorf("its Calendar's ColorFunc reads a *%s, but the table lists %s: write it over *%s", c.colorModel.Name(), probe.Model(), probe.Model())
	}
	bound := &bind.Calendar{Start: start.Column, Days: days, View: c.view, Color: c.colorOf, Editable: map[string]bind.Editable{}}
	shown := &schema.Calendar{Start: start.Column, Color: c.color, DefaultView: c.view}
	if days {
		shown.WithoutTime = new(true)
	}
	if bound.View == "" {
		bound.View = schema.CalendarViewMonth
	}
	if c.withoutMoves {
		shown.WithoutMoves = new(true)
	} else {
		bound.Editable[start.Column] = bind.Editable{Label: start.Label()}
	}
	if c.end != nil {
		end, endDays, err := moment(probe, c.end)
		if err != nil {
			return err
		}
		if endDays != days {
			return fmt.Errorf("its Calendar starts a record at %s and ends it at %s, one a date and the other an instant: give it two of a kind", start.Column, end.Column)
		}
		bound.End, shown.End = end.Column, end.Column
		if !c.withoutMoves {
			bound.Editable[end.Column] = bind.Editable{Label: end.Label()}
		}
	}
	if c.title != nil {
		title, err := probe.Resolve(c.title)
		if err != nil {
			return fmt.Errorf("its Calendar's title: %w", err)
		}
		shown.Title = title.Column
	}
	table.Calendar, table.Schema.Calendar = bound, shown

	return nil
}

func moment(probe *bind.Probe, ptr any) (field bind.Field, days bool, err error) {
	if field, err = probe.Resolve(ptr); err != nil {
		return field, false, fmt.Errorf("its Calendar: %w", err)
	}
	held := field.Type
	if held.Kind() == reflect.Pointer {
		held = held.Elem()
	}
	days = held == reflect.TypeFor[date.Date]()
	if !days && held != reflect.TypeFor[time.Time]() {
		return field, false, fmt.Errorf("its Calendar reads the %s column, whose type %s is neither a time.Time nor a date.Date", field.Column, field.Type)
	}

	return field, days, nil
}
