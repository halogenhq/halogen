// Package admin holds the catalog table for "Tables, queries and filters".
package admin

//#region tables/index/2
import (
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductsTable shows the category and price beside each product.
func ProductsTable(p *models.Product) *table.Table {
	var labels []i18n.ValueLabel
	var colors []schema.ValueColor
	for _, status := range models.ProductStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
		colors = append(colors, table.ValueColor(status, status.Color()))
	}
	return table.New(
		table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
		table.NewRelationshipTextColumn(&p.Category, "name").Label("Category"),
		table.NewTextColumn(&p.Price).Money("USD").Sortable(),
		table.NewTextColumn(&p.Status).Badge().Labels(labels...).Colors(colors...),
	).Filters(
		table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
	)
}

//#endregion tables/index/2
