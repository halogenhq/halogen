// Package widgets holds the widget sample of the page "Calendar" (docs/tables/calendar.md).
package widgets

//#region tables/calendar/3
import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// Shipments is the month's shipments, day by day.
type Shipments struct{}

// Heading returns the calendar's heading.
func (Shipments) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Shipments"
}

// Content returns the orders' calendar.
func (Shipments) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.CalendarWidget[models.Order], error) {
	return widgets.NewCalendarWidget[models.Order]().View(schema.CalendarViewAgenda), nil
}

//#endregion tables/calendar/3
