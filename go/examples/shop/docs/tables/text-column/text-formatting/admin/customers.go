package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CustomerSinceTable shows the day each customer joined.
func CustomerSinceTable(c *models.Customer) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-2
		table.NewTextColumn(&c.CreatedAt).
			Label("Customer since").
			Date(),
		//#endregion tables/text-column/text-formatting-2
	)
}
