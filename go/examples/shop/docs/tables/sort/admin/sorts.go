// Package admin holds the samples of the Go edition's page "Sort a table"
// (docs/go/tables/sort.md).
package admin

//#region tables/sort/1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable sorts the orders by number, customer, total or placement time,
// newest first until the user picks another order.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Prefix("#").Sortable(),
		table.NewRelationshipTextColumn(&o.Customer, "name").Label("Customer").Sortable(),
		table.NewTextColumn(&o.Total).Money("USD").Sortable(),
		table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
	).DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

//#endregion tables/sort/1

//#region tables/sort/2

// CustomersTable lists the customers by country, then by name.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Country),
		table.NewTextColumn(&c.Name),
	).DefaultSortBy(
		table.NewSort(&c.Country, table.SortDirectionAsc),
		table.NewSort(&c.Name, table.SortDirectionAsc),
	)
}

//#endregion tables/sort/2

//#region tables/sort/4

// ShippedFirst lists the orders not yet shipped before the others.
func ShippedFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Sortable().
			SortNulls(table.NullsFirst),
	)
}

//#endregion tables/sort/4

//#region tables/sort/5

// SortCodes orders the SKUs by their characters.
func SortCodes(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.SKU).
			Sortable().
			SortCollation(table.CollationBinary),
	)
}

//#endregion tables/sort/5
