// Package admin holds Shop's own texts for docs/panels/languages.md.
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

func productsTable(p *models.Product) *table.Table {
	//#region panels/languages/9
	return table.New(table.NewTextColumn(&p.Stock).Label("In stock"))
	//#endregion panels/languages/9
}
