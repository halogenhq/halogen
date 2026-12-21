// Package admin holds the table for "Search and sort loaded records in the browser".
package admin

//#region tables/custom-data/client-side-1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CategoriesTable lets the team search the loaded shelves and sort by size.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name).Sortable().Searchable(),
		table.NewCountTextColumn(&c.Products).Label("Products").Sortable(),
	).ClientSide()
}

//#endregion tables/custom-data/client-side-1
