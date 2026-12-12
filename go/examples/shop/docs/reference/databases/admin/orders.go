// Package admin holds the order list for "Database compatibility and behavior".
package admin

//#region reference/databases/2
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderTable puts unshipped orders first when sorting by shipment.
func OrderTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).
			Sortable().
			Searchable().
			WithoutSearchFolding().
			SortCollation(table.CollationBinary),
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Sortable().
			SortNulls(table.NullsFirst),
	)
}

//#endregion reference/databases/2
