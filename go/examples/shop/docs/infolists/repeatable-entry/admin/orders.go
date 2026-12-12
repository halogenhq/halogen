package admin

//#region infolists/repeatable-entry/9
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ItemsInfolist shows an order's items, refusing an order of more than 100.
func ItemsInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewRelationshipRepeatableEntry(&o.Items).
			Schema(func(i *models.OrderItem) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&i.Quantity),
					entries.NewTextEntry(&i.UnitPrice).Money("USD"),
				}
			}).
			MaxItemsForProcessing(100),
	)
}

//#endregion infolists/repeatable-entry/9
