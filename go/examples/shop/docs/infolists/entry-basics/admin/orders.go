package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// CreatedForm shows how long ago an order was taken, on every page but
// Create's.
func CreatedForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required(),
		//#region infolists/entry-basics/8
		entries.NewTextEntry(&o.CreatedAt).
			Label("Created").
			Since().
			HiddenOn(schema.OperationCreate),
		//#endregion infolists/entry-basics/8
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
