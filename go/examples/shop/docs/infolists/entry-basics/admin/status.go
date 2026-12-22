package admin

//#region infolists/entry-basics/13
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// StatusOrders offers Mark as shipped beside the order's status.
func StatusOrders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		RecordActions(action.NewRecordAction(MarkAsShipped{})).
		Infolist(StatusInfolist).
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) }).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

// StatusInfolist shows the status as a badge with the action beside it.
func StatusInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Status).
			Badge().
			EnumLabels(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...).
			SuffixAction[MarkAsShipped](),
	)
}

//#endregion infolists/entry-basics/13
