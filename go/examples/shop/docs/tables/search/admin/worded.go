package admin

import (
	"time"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/search/3

// WordedTable says what the search looks in.
func WordedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewTextColumn(&o.Notes).Searchable(),
	).SearchPlaceholder("Search by order number or note")
}

//#endregion tables/search/3

//#region tables/searching/debounce

// QuickTable searches sooner after the last key.
func QuickTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).SearchDebounce(250 * time.Millisecond)
}

//#endregion tables/searching/debounce

//#region tables/searching/on-blur

// PatientTable searches once the user leaves the box or presses Enter.
func PatientTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).SearchOnBlur()
}

//#endregion tables/searching/on-blur
