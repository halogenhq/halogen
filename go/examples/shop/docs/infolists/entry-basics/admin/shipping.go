package admin

//#region infolists/entry-basics/19
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ShippingInfolist offers Mark as shipped beside the Shipping heading, over
// the shipment's time and country.
func ShippingInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		form.NewSection("Shipping").
			HeaderActions(entries.HeaderAction[MarkAsShipped]()).
			Schema(
				entries.NewTextEntry(&o.ShippedAt).
					DateTime().
					Placeholder("Not shipped yet"),
				entries.NewTextEntry(&o.ShippingCountry).Label("Ships to"),
			),
	)
}

//#endregion infolists/entry-basics/19
