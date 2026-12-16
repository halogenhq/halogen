// Package admin holds the samples of the Go edition's page "Search a table"
// (docs/go/tables/search.md).
package admin

//#region tables/search/1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable finds an order by its number, its customer's name, its ID or
// the country it ships to.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Prefix("#").Searchable(),
		table.NewRelationshipTextColumn(&o.Customer, "name").Label("Customer").Searchable(),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Searchable(&o.ID, &o.ShippingCountry)
}

//#endregion tables/search/1

//#region tables/search/2

// NotesTable finds the orders whose notes hold the whole phrase.
func NotesTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Notes).Searchable(),
	).WithoutSplitSearchTerms()
}

//#endregion tables/search/2

//#region tables/search/7

// FindByEmail finds an order by its customer's email, which no column shows.
func FindByEmail(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).Searchable(&o.ID, table.NewRelatedSearch(&o.Customer, "email"))
}

//#endregion tables/search/7
