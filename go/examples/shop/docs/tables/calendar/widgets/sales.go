// Package widgets holds the widget sample of the page "Calendar" (docs/tables/calendar.md).
package widgets

//#region tables/calendar/widget
import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// Sales is the month's sales, day by day.
type Sales struct{}

// Heading returns the calendar's heading.
func (Sales) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Sales"
}

// Content returns the products' calendar.
func (Sales) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.CalendarWidget[models.Product], error) {
	return widgets.NewCalendarWidget[models.Product]().View(schema.CalendarViewAgenda), nil
}

//#endregion tables/calendar/widget
