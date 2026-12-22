package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/search/8

// EmailsTable finds any part of an email through a trigram index.
func EmailsTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Email).Searchable(),
	).SearchMode(schema.SearchModeTrigram)
}

//#endregion tables/search/8

//#region tables/search/6

// ContactsTable searches the emails and the phones in boxes of their own.
func ContactsTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Email).SearchableIndividually().WithoutGlobalSearch(),
		table.NewTextColumn(&c.Phone).SearchableIndividually(),
	)
}

//#endregion tables/search/6
