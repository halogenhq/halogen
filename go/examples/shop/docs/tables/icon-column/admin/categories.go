package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/icon-column/stored

// ShelfIconsTable draws the icon that each category stores beside its name.
func ShelfIconsTable(c *models.Category) *table.Table {
	return table.New(
		table.NewIconColumn(&c.Icon),
		table.NewTextColumn(&c.Name),
	)
}

//#endregion tables/icon-column/stored
