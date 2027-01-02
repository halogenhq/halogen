package widgets

import (
	"context"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CalendarWidget is the calendar of the records of the model M's resource in
// the panel, which its table offers with Calendar, over the records that the
// resource lets the user reach. It shows only to a user whom the resource's
// policy lets list them, across the grid's width, and a click on a record
// opens its page:
//
//	func (Agenda) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.CalendarWidget[models.Meetup], error) {
//		return widgets.NewCalendarWidget[models.Meetup]().View(schema.CalendarViewAgenda), nil
//	}
//
// The calendar keeps its date and its view in the page's query string under
// the widget's name, as agenda[date]=2026-12-24.
type CalendarWidget[M any] struct {
	table *TableWidget[M]
}

// NewCalendarWidget returns a widget of the calendar of M's resource.
func NewCalendarWidget[M any]() *CalendarWidget[M] {
	return &CalendarWidget[M]{table: NewTableWidget[M]()}
}

// View opens the calendar on view, in place of its default view.
func (c *CalendarWidget[M]) View(view schema.CalendarView) *CalendarWidget[M] {
	c.table.defaults.View = string(view)

	return c
}

// Scope narrows the records as [TableWidget.Scope] does.
func (c *CalendarWidget[M]) Scope(scope func(query *model.Builder[M]) *model.Builder[M]) *CalendarWidget[M] {
	c.table.Scope(scope)

	return c
}

// Filter sets one of the table's filters as [TableWidget.Filter] does.
func (c *CalendarWidget[M]) Filter(name string, value any) *CalendarWidget[M] {
	c.table.Filter(name, value)

	return c
}

func (*CalendarWidget[M]) component() string { return "CalendarWidget" }

func (*CalendarWidget[M]) whenVisible() bool { return true }

func (*CalendarWidget[M]) model() reflect.Type { return reflect.TypeFor[M]() }

func (*CalendarWidget[M]) columnSpan() schema.Responsive[schema.ColumnSpan] {
	return schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}
}

func (c *CalendarWidget[M]) data(ctx context.Context, run bind.WidgetRun) (any, error) {
	if err := errors.Join(c.table.problems...); err != nil {
		return nil, fmt.Errorf("the calendar widget of %s: %w", reflect.TypeFor[M]().Name(), err)
	}
	c.table.defaults.Layout = schema.ListLayoutCalendar

	return c.table.data(ctx, run)
}
