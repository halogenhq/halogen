package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CustomerOrders is a customer's orders, under the customer's edit page,
// within the scope and the policy of the panel's order resource. List it with
// `.RelationManagers(CustomerOrders())` on the customer resource.
func CustomerOrders() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(o *models.Customer) *[]models.Order { return &o.Orders }).
		Form(func(r *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&r.Number).MaxLength(20).Required().Unique(),
				form.NewSelect(&r.Status).EnumOptions(
					models.OrderStatusPending,
					models.OrderStatusProcessing,
					models.OrderStatusShipped,
					models.OrderStatusDelivered,
					models.OrderStatusCancelled,
				),
				form.NewTextInput(&r.Total).Required(),
				form.NewTextInput(&r.ShippingCountry).MaxLength(100).Required(),
				form.NewTextarea(&r.Notes),
				form.NewDateTimePicker(&r.PlacedAt).Required(),
				form.NewDateTimePicker(&r.ShippedAt),
				form.NewTextInput(&r.LockVersion),
				form.NewSelect(&r.ShippingMethod).EnumOptions(
					models.ShippingMethodStandard,
					models.ShippingMethodExpress,
					models.ShippingMethodPickup,
				),
				form.NewToggle(&r.GiftWrap),
				form.NewTimePicker(&r.DeliverAfter),
				form.NewSelect(&r.UserID).Relationship(&r.User, "name").Searchable(),
			)
		}).
		Table(func(r *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&r.ID).Label("ID").Sortable(),
				table.NewTextColumn(&r.Number).Searchable().Sortable(),
				table.NewTextColumn(&r.Status).Badge().Sortable().Labels(
					table.ValueLabel(models.OrderStatusPending, models.OrderStatusPending.Label()),
					table.ValueLabel(models.OrderStatusProcessing, models.OrderStatusProcessing.Label()),
					table.ValueLabel(models.OrderStatusShipped, models.OrderStatusShipped.Label()),
					table.ValueLabel(models.OrderStatusDelivered, models.OrderStatusDelivered.Label()),
					table.ValueLabel(models.OrderStatusCancelled, models.OrderStatusCancelled.Label()),
				),
				table.NewTextColumn(&r.Total).Numeric(2).Sortable(),
				table.NewTextColumn(&r.ShippingCountry).Searchable().Sortable(),
				table.NewTextColumn(&r.PlacedAt).DateTime().Sortable(),
				table.NewTextColumn(&r.ShippedAt).DateTime().Sortable(),
				table.NewTextColumn(&r.CreatedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&r.UpdatedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&r.LockVersion).Numeric(0).Sortable(),
				table.NewTextColumn(&r.ShippingMethod).Badge().Sortable().Labels(
					table.ValueLabel(models.ShippingMethodStandard, models.ShippingMethodStandard.Label()),
					table.ValueLabel(models.ShippingMethodExpress, models.ShippingMethodExpress.Label()),
					table.ValueLabel(models.ShippingMethodPickup, models.ShippingMethodPickup.Label()),
				),
				table.NewIconColumn(&r.GiftWrap).Boolean().Sortable(),
				table.NewTextColumn(&r.DeliverAfter).Sortable(),
			).Filters(
				table.NewSelectFilter(&r.Status).EnumOptions(
					models.OrderStatusPending,
					models.OrderStatusProcessing,
					models.OrderStatusShipped,
					models.OrderStatusDelivered,
					models.OrderStatusCancelled,
				),
				table.NewSelectFilter(&r.ShippingMethod).EnumOptions(
					models.ShippingMethodStandard,
					models.ShippingMethodExpress,
					models.ShippingMethodPickup,
				),
				table.NewTernaryFilter(&r.GiftWrap),
				table.NewRelationshipSelectFilter(&r.User, "name").Searchable(),
			)
		}).
		RecordActions(action.NewEditAction(), action.NewDeleteAction())
}
