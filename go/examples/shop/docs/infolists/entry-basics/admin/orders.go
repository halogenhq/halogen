package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ShipmentForm shows on Edit alone when the order shipped.
func ShipmentForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required(),
		//#region infolists/entries/visible-on
		entries.NewTextEntry(&o.ShippedAt).
			DateTime().
			Placeholder("Not shipped yet").
			VisibleOn(schema.OperationEdit),
		//#endregion infolists/entries/visible-on
	)
}

// ShippedInfolist shows an order's shipment once it has shipped.
func ShippedInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/entry-basics/12
		entries.NewTextEntry(&o.ShippedAt).
			DateTime().
			VisibleFunc(func(o *models.Order) bool { return o.ShippedAt != nil }),
		//#endregion infolists/entry-basics/12
	)
}

//#region infolists/entries/column-span-full

// FullWidthNotesInfolist gives the notes a row below the number and the total.
func FullWidthNotesInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		form.NewGrid().Schema(
			entries.NewTextEntry(&o.Number),
			entries.NewTextEntry(&o.Total).Money("USD"),
			entries.NewTextEntry(&o.Notes).ColumnSpanFull(),
		),
	)
}

//#endregion infolists/entries/column-span-full

// TotalAtTheEndInfolist places the total at the end of its row.
func TotalAtTheEndInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/alignment
		entries.NewTextEntry(&o.Total).Money("USD").Alignment(schema.AlignmentEnd),
		//#endregion infolists/entries/alignment
	)
}
