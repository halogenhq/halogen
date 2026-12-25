// Package admin holds the samples of the page "Searching"
// (docs/tables/searching.md).
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/searching/extra-fields

// FindByCountry also searches the ID and the country, which no column shows.
func FindByCountry(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).Searchable(&o.ID, &o.ShippingCountry)
}

//#endregion tables/searching/extra-fields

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
