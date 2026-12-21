package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, newest first, which the team works
// through by status from the list's tabs, exports as the list shows them,
// and ships from each row or a selection. An order is written beside an aside that keeps where it is on
// its way in view, and read on its View page with what the customer ordered
// under it.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny:    policies.ViewAnyOrders,
			Create:     policies.CreateOrder,
			Update:     policies.UpdateOrder,
			Delete:     policies.DeleteOrder,
			ShareViews: policies.ShareOrderViews,
		}).
		NavigationIcon(schema.IconShoppingCart).
		NavigationGroup(sales).
		NavigationSort(1).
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
					//#region forms/field-basics/form-actions-2
					form.NewTextInput(&o.ShippingCountry).
						Required().
						MaxLength(100).
						SuffixAction(action.NewFormAction(UseCustomerCountry{})),
					//#endregion forms/field-basics/form-actions-2
					form.NewDateTimePicker(&o.PlacedAt).Required().BeforeDate(form.RelativeDateNow),
					// Couriers deliver from 8 am to 8 pm, on the half hour.
					form.NewTimePicker(&o.DeliverAfter).
						MinTime("08:00").
						MaxTime("20:00").
						MinutesStep(30).
						HelperText("When the customer is home to take the parcel."),
					form.NewHidden(&o.UserID).FillOnCreateFunc(func(ctx context.Context) (*int64, error) {
						return &auth.User[models.User](ctx).ID, nil
					}),
					form.NewRadio(&o.ShippingMethod).
						EnumOptions(models.ShippingMethodStandard, models.ShippingMethodExpress, models.ShippingMethodPickup).
						Default(models.ShippingMethodStandard),
					form.NewCheckbox(&o.GiftWrap).HelperText("Ships without its prices on the packing slip."),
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
				table.NewTextColumn(&o.Number).
					Label("Order").
					Prefix("#").
					Sortable().
					Searchable().
					Summarize(table.NewCount().Label("Orders")),
				table.NewRelationshipTextColumn(&o.Customer, "name").
					Label("Customer").
					Description(&o.ShippingCountry).
					Sortable().
					Searchable(),
				table.NewTextColumn(&o.Status).
					Badge().
					Labels(statusLabels(models.OrderStatuses)...).
					Colors(statusColors(models.OrderStatuses)...).
					IconFunc(func(o *models.Order) schema.Icon { return o.Status.Icon() }).
					Sortable(),
				table.NewCountTextColumn(&o.Items).Label("Items"),
				table.NewTextColumn(&o.Total).Money("USD").Sortable(),
				table.NewTextColumn(&o.PlacedAt).Label("Placed").DateTime().Sortable(),
			).Tabs(
				table.NewTab("all"),
				table.NewTab("pending").
					Icon(schema.IconClock).
					Filter(&o.Status, models.OrderStatusPending).
					BadgeCount().
					BadgeColor(schema.ColorWarning),
				table.NewTab("processing").
					Icon(schema.IconPackage).
					Filter(&o.Status, models.OrderStatusProcessing).
					BadgeCount().
					BadgeColor(schema.ColorInfo),
				table.NewTab("shipped").Icon(schema.IconTruck).Filter(&o.Status, models.OrderStatusShipped),
				table.NewTab("delivered").Icon(schema.IconPackageCheck).Filter(&o.Status, models.OrderStatusDelivered),
				table.NewTab("cancelled").Icon(schema.IconCircleX).Filter(&o.Status, models.OrderStatusCancelled),
			).
				Groups(
					table.NewGroup(&o.Status).Labels(statusLabels(models.OrderStatuses)...).Collapsible(),
					table.NewDateGroup(&o.PlacedAt).Label("Day placed").Descending(),
				).
				Filters(table.NewDateFilter(&o.PlacedAt).Label("Placed"), orderSegment(o)).
				SearchPlaceholder("Search by order number or customer").
				DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
		}).
		Infolist(func(o *models.Order) *entries.Infolist {
			return entries.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
				form.NewSection("Order").Columns(2).Schema(
					entries.NewTextEntry(&o.Number).Prefix("#"),
					entries.NewRelationshipTextEntry(&o.Customer, "name").Label("Customer"),
					entries.NewTextEntry(&o.Total).Money("USD"),
					entries.NewTextEntry(&o.ShippingCountry),
					entries.NewTextEntry(&o.PlacedAt).Label("Placed").DateTime(),
					entries.NewTextEntry(&o.Notes).Placeholder("No notes").ColumnSpanFull(),
				),
				form.NewSection("Status").WithoutGrow().Schema(
					entries.NewTextEntry(&o.Status).
						Badge().
						Labels(statusLabels(models.OrderStatuses)...).
						Colors(statusColors(models.OrderStatuses)...),
					entries.NewTextEntry(&o.ShippedAt).
						Label("Shipped").
						Since().
						Placeholder("Not shipped"),
				),
			))
		}).
		Export(ordersExport).
		RelationManagers(OrderItemsManager()).
		RecordActions(
			action.NewRecordAction(MarkAsShipped{}),
			action.NewActionGroup(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()),
		).
		// AI clients and the assistant read the orders without their notes,
		// ship them, and delete one once the user confirms it.
		//#region integrations/resource-access/orders
		AI(func(o *models.Order) *ai.Access {
			return ai.NewReadAccess().
				Description("Orders awaiting shipment or already with the carrier.").
				Delete().
				Action[MarkAsShipped]().
				BulkAction[MarkSelectedAsShipped]().
				WithoutFields(&o.Notes)
		}).
		//#endregion integrations/resource-access/orders
		//#region actions/bulk-actions/2
		ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{}), action.NewDeleteBulkAction())
	//#endregion actions/bulk-actions/2
}
