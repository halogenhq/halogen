// Package admin holds the samples for "Summarize columns".
package admin

//#region tables/grouping/summaries-1
import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ItemsTable counts units and shows the average quantity per line.
func ItemsTable(i *models.OrderItem) *table.Table {
	return table.New(
		table.NewRelationshipTextColumn(&i.Product, "name").Label("Product"),
		table.NewTextColumn(&i.Quantity).Summarize(table.NewSum(), table.NewAverage()),
	)
}

//#endregion tables/grouping/summaries-1

//#region tables/grouping/summaries-2

// OrdersTable shows the ordering period and how many orders have shipped.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).Date().Summarize(table.NewRange()),
		table.NewTextColumn(&o.ShippedAt).Date().Summarize(table.NewCount().Label("Shipped")),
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

//#region tables/grouping/summaries-4

// Units labels the sum and formats it for a US warehouse.
func Units(i *models.OrderItem) *table.TextColumn {
	return table.NewTextColumn(&i.Quantity).Summarize(table.NewSum().Label("Units").Locale("en-US"))
}

//#endregion tables/grouping/summaries-4
