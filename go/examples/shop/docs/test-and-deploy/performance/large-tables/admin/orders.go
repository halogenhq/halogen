package admin

//#region test-and-deploy/performance/large-tables-3
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersByKeyset reads each page of orders from the last one's place.
func OrdersByKeyset(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).
		CursorPaginate().
		DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

//#endregion test-and-deploy/performance/large-tables-3

// LazyItems loads a manager's items after its tab, which already waits for
// the user to open it, so the panel refuses it at boot.
func LazyItems(i *models.OrderItem) *table.Table {
	return table.New(table.NewTextColumn(&i.Quantity)).LazyLoaded()
}
