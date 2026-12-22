// Package admin holds the single creation of the page "Resource pages"
// (docs/resources/listing-records.md).
package admin

//#region resources/pages/simple-resources-3
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CategoriesTable closes the create modal after each category.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable()).
		WithoutCreateAnother()
}

//#endregion resources/pages/simple-resources-3
