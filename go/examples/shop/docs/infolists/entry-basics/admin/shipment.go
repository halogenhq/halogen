package admin

//#region infolists/entry-basics/3
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// ShipmentInfolist shows when an order shipped, or that it hasn't yet.
func ShipmentInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.ShippedAt).
			DateTime().
			Placeholder("Not shipped yet"),
	)
}

//#endregion infolists/entry-basics/3
