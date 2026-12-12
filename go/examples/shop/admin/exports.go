package admin

import (
	"halogenhq.dev/halogen/export"

	"shop/models"
)

// ordersExport writes the orders that the list matches, in its order, as a
// CSV file of the columns that the team sees in the list.
func ordersExport(*models.Order) *export.Exporter {
	return export.New()
}
