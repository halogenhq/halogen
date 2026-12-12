package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, newest first, which the team works
// through by status from the list's tabs and ships from each row or a
// selection. An order is written beside an aside that keeps where it is on
// its way in view.
func Orders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
				form.NewSection("Order").Columns(2).Schema(
					form.NewTextInput(&o.Number).
						Prefix("#").
						Required().
						MaxLength(20).
						Unique(),
					form.NewSelect(&o.CustomerID).
						Relationship(&o.Customer, "name").
						Label("Customer").
						Searchable().
						Required(),
					form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
					//#region forms/form-actions/2
					form.NewTextInput(&o.ShippingCountry).
						Required().
						MaxLength(100).
						SuffixAction(action.NewFormAction(UseCustomerCountry{})),
					//#endregion forms/form-actions/2
					form.NewDateTimePicker(&o.PlacedAt).Required(),
					form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
				),
				form.NewSection("Status").WithoutGrow().Schema(
					form.NewToggleButtons(&o.Status).
						EnumOptions(models.OrderStatuses...).
						Colors(statusButtonColors(models.OrderStatuses)).
						Icons(statusIcons(models.OrderStatuses)).
						Default(models.OrderStatusPending).
						Columns(1),
					form.NewDateTimePicker(&o.ShippedAt),
				),
			))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Label("Order").Prefix("#").Sortable().Searchable(),
				table.NewRelationshipTextColumn(&o.Customer, "name").
					Label("Customer").
					Description(&o.ShippingCountry).
					Sortable().
					Searchable(),
				table.NewTextColumn(&o.Status).
					Badge().
					Labels(statusLabels(models.OrderStatuses)...).
					Colors(statusColors(models.OrderStatuses)...).
					Sortable(),
				table.NewCountTextColumn(&o.Items).Label("Items"),
				table.NewTextColumn(&o.Total).Money("USD").Sortable(),
				table.NewTextColumn(&o.PlacedAt).Label("Placed").DateTime().Sortable(),
			).Tabs(
				table.NewTab("all"),
				table.NewTab("pending").
					Icon("clock").
					Filter(&o.Status, models.OrderStatusPending).
					BadgeCount().
					BadgeColor(schema.ColorWarning),
				table.NewTab("processing").
					Icon("package").
					Filter(&o.Status, models.OrderStatusProcessing).
					BadgeCount().
					BadgeColor(schema.ColorInfo),
				table.NewTab("shipped").Icon("truck").Filter(&o.Status, models.OrderStatusShipped),
				table.NewTab("delivered").Icon("package-check").Filter(&o.Status, models.OrderStatusDelivered),
				table.NewTab("cancelled").Icon("circle-x").Filter(&o.Status, models.OrderStatusCancelled),
			).DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
		}).
		RecordActions(
			action.NewRecordAction(MarkAsShipped{}),
			action.NewActionGroup(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()),
		).
		ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{}), action.NewDeleteBulkAction())
}
