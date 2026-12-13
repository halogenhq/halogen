// Package admin holds the single creation of the Go edition's page "Manage
// records in modals" (docs/go/resources/simple-resources.md).
package admin

//#region resources/simple-resources/3
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CategoriesTable closes the create modal after each category.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable()).
		WithoutCreateAnother()
}

//#endregion resources/simple-resources/3
