package admin

//#region tables/saved-views/5
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CustomersTable opens without a remembered query or a Views menu.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable()).
		WithoutSavedViews().
		WithoutQueryPersistence()
}

//#endregion tables/saved-views/5
