package admin

//#region infolists/text-entry/delivery
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// DeliveryInfolist shows an order's number with where the carrier has it.
func DeliveryInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Number),
		entries.NewLoadedTextEntry("delivery", func(o *models.Order) string { return o.Number }, deliveries).
			Placeholder("Not with the carrier"),
	)
}

//#endregion infolists/text-entry/delivery
