package admin

//#region tables/search/3
import (
	"time"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// WordedTable says what the search looks in, and searches sooner.
func WordedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewRelationshipTextColumn(&o.Customer, "name").Label("Customer").Searchable(),
	).
		SearchPlaceholder("Search by order number or customer").
		SearchDebounce(250 * time.Millisecond)
}

//#endregion tables/search/3
