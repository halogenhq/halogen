package admin

//#region infolists/entry-basics/19
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// ShippingOrders offers Mark as shipped in the order's Shipping section.
func ShippingOrders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		RecordActions(action.NewRecordAction(MarkAsShipped{})).
		Infolist(func(o *models.Order) *entries.Infolist {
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
		}).
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) }).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

//#endregion infolists/entry-basics/19
