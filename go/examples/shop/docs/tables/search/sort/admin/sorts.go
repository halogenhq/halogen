// Package admin holds the sorting samples of the page "Sorting & Pagination"
// (docs/tables/sorting-and-pagination.md).
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/search/sort-1

// OrdersTable sorts the orders by customer or total.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewRelationshipTextColumn(&o.Customer, "name").Label("Customer").Sortable(),
		table.NewTextColumn(&o.Total).Money("USD").Sortable(),
	)
}

//#endregion tables/search/sort-1

//#region tables/sorting-and-pagination/default-sort

// NewestFirst opens on the orders placed last.
func NewestFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
	).DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

//#endregion tables/sorting-and-pagination/default-sort

//#region tables/search/sort-2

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

//#endregion tables/search/sort-2

//#region tables/search/sort-4

// ShippedFirst lists the orders not yet shipped before the others.
func ShippedFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Sortable().
			SortNulls(table.NullsFirst),
	)
}

//#endregion tables/search/sort-4

//#region tables/search/sort-5

// SortCodes orders the SKUs by their characters.
func SortCodes(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.SKU).
			Sortable().
			SortCollation(table.CollationBinary),
	)
}

//#endregion tables/search/sort-5
