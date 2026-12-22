// Package admin holds the samples of the page "Layout"
// (docs/tables/layout.md).
package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/layout/3

// FulfilmentTable heads where each order ships to and when it shipped
// together.
func FulfilmentTable(o *models.Order) *table.Table {
	return table.New().ColumnGroup(table.NewColumnGroup(
		"Fulfilment",
		table.NewTextColumn(&o.ShippingCountry).Label("Ships to"),
		table.NewTextColumn(&o.ShippedAt).DateTime().Placeholder("Not yet"),
	))
}

//#endregion tables/layout/3

//#region tables/layout/4

// ArrangedTable lets the user show, hide, order and size the status and
// total columns from a modal.
func ArrangedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Status).Toggleable(),
		table.NewTextColumn(&o.Total).Money("USD").Toggleable(),
	).
		ColumnManagerLayout(schema.ColumnManagerLayoutModal).
		ColumnManagerColumns(2)
}

//#endregion tables/layout/4

//#region tables/layout/column-group-alignment

// DeliveryTable starts a long heading at its columns' start, over as many
// lines as it needs.
func DeliveryTable(o *models.Order) *table.Table {
	return table.New().ColumnGroup(table.NewColumnGroup(
		"Fulfilment and delivery",
		table.NewTextColumn(&o.ShippingCountry).Label("Ships to"),
		table.NewTextColumn(&o.ShippedAt).Date().Placeholder("Not yet"),
	).
		Alignment(schema.AlignmentStart).
		WrapHeader())
}

//#endregion tables/layout/column-group-alignment

//#region tables/layout/record-click

// PreviewedTable opens each order's View page over the list.
func PreviewedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).
		RecordClick(schema.RecordClickPreview)
}

//#endregion tables/layout/record-click

//#region tables/layout/record-click-select

// PickedTable selects each order that the user clicks.
func PickedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).
		RecordClick(schema.RecordClickSelect)
}

//#endregion tables/layout/record-click-select

//#region tables/layout/expand

// NotedTable expands one order at a time to its delivery note.
func NotedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).
		Expand(entries.New(entries.NewTextEntry(&o.Notes).Label("Delivery note"))).
		ExpandSingle().
		RecordClick(schema.RecordClickExpand)
}

//#endregion tables/layout/expand
