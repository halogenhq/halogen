package admin

//#region tutorial/orders/7
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderList lists orders by status and edits their shipping details.
func OrderList() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		NavigationIcon(schema.IconShoppingCart).
		NavigationGroup("Sales").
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
					form.NewTextInput(&o.ShippingCountry).
						Required().MaxLength(100),
					form.NewDateTimePicker(&o.PlacedAt).Required(),
					form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
				),
				form.NewSection("Status").WithoutGrow().Schema(
					form.NewToggleButtons(&o.Status).
						EnumOptions(models.OrderStatuses...).
						Colors(buttonColors(models.OrderStatuses)).
						Icons(buttonIcons(models.OrderStatuses)).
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
					Searchable(),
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
				SearchPlaceholder("Search by order number or customer").
				DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
		})
}

//#endregion tutorial/orders/7
