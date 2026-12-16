package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region extending/custom-components/9

// StockTable draws each product's stock as a bar at the end of its cell.
func StockTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Description(&p.SKU).Searchable(),
		StockLevel(&p.Stock).
			Label("Stock").
			Sortable().
			Alignment(schema.AlignmentEnd).
			HeaderTooltip("Units on the shelf"),
	)
}

//#endregion extending/custom-components/9

//#region extending/custom-components/10

// StockInfolist draws the same bar after the product's name.
func StockInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		StockLevelEntry(&p.Stock).Label("Stock"),
	)
}

//#endregion extending/custom-components/10
