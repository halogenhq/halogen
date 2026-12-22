package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/editable-cells/select-column-search

// StateSearch finds a state by its name.
func StateSearch(c *models.Customer) *table.SelectColumn {
	return table.NewSelectColumn(&c.Region).Options(
		form.Option("California", "California"),
		form.Option("New York", "New York"),
		form.Option("Texas", "Texas"),
	).SearchableOptions()
}

//#endregion tables/editable-cells/select-column-search

//#region tables/editable-cells/select-column-placeholder

// State names the empty choice.
func State(c *models.Customer) *table.SelectColumn {
	return table.NewSelectColumn(&c.Region).Options(
		form.Option("California", "California"),
		form.Option("New York", "New York"),
		form.Option("Texas", "Texas"),
	).Placeholder("No state")
}

//#endregion tables/editable-cells/select-column-placeholder

//#region tables/editable-cells/select-column-required

// KnownState keeps the state once the customer has one.
func KnownState(c *models.Customer) *table.SelectColumn {
	return table.NewSelectColumn(&c.Region).Options(
		form.Option("California", "California"),
		form.Option("New York", "New York"),
		form.Option("Texas", "Texas"),
	).WithoutSelectablePlaceholder()
}

//#endregion tables/editable-cells/select-column-required
