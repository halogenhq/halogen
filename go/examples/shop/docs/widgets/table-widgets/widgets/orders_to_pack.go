// Package widgets holds the table widgets of the Go edition's page "Table
// widgets" (docs/go/widgets/table-widgets.md).
package widgets

//#region widgets/table-widgets/1
import (
	"context"
	"time"

	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrdersToPack is the paid orders that wait to be packed, oldest first, with
// the list's row actions.
type OrdersToPack struct{}

// Heading returns the table's heading.
func (OrdersToPack) Heading(*widgets.Context[models.User, struct{}]) string {
	return "To pack"
}

// Content returns the orders' table.
func (OrdersToPack) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Order], error) {
	return widgets.NewTableWidget[models.Order]().
		Filter(table.TabKey, "processing").
		DefaultSort(func(o *models.Order) *time.Time { return &o.PlacedAt }, table.SortDirectionAsc).
		RecordActions(), nil
}

//#endregion widgets/table-widgets/1
