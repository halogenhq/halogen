// Package admin holds the samples of the page "Summaries"
// (docs/tables/summaries.md).
package admin

import (
	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/summaries/average

// AverageTable shows the average stock beside the total.
func AverageTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Summarize(table.NewSum(), table.NewAverage()),
	)
}

//#endregion tables/summaries/average

//#region tables/summaries/inputs

// StockInputsTable totals the stock that the inputs correct.
func StockInputsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextInputColumn(&p.Stock).Suffix("units").Summarize(table.NewSum()),
	)
}

//#endregion tables/summaries/inputs

//#region tables/grouping/summaries-2

// OrdersTable shows the ordering period and how many orders have shipped.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).Date().Summarize(table.NewRange()),
		table.NewTextColumn(&o.ShippedAt).Date().Summarize(table.NewCount()),
	)
}

//#endregion tables/grouping/summaries-2

//#region tables/grouping/summaries-count-icons

// PackingTable counts the orders to gift wrap and the plain ones.
func PackingTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewIconColumn(&o.GiftWrap).TrueIcon(schema.IconGift).
			Labels(table.ValueLabel(true, "Gift wrapped"), table.ValueLabel(false, "Plain")).
			Summarize(table.NewCount().Icons()),
	)
}

//#endregion tables/grouping/summaries-count-icons

//#region tables/summaries/custom

// CountriesTable counts the countries that the orders ship to.
func CountriesTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.ShippingCountry).Summarize(
			table.NewCustomSummary[int64]("countries", db.Raw("count(distinct shipping_country)")).Label("Countries"),
		),
	)
}

//#endregion tables/summaries/custom

//#region tables/grouping/summaries-4

// GermanTable labels the sum and writes it as Germans do.
func GermanTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Summarize(table.NewSum().Label("Units").Locale("de-DE")),
	)
}

//#endregion tables/grouping/summaries-4
