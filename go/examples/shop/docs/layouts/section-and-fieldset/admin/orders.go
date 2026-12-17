// Package admin holds the samples of the Go edition's page "Section, Fieldset
// and Group" (docs/go/layouts/section-and-fieldset.md) that a panel's package
// holds.
package admin

//#region layouts/section-and-fieldset/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose form keeps an order's status beside
// what the customer ordered.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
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
					form.NewTextInput(&o.Number).Prefix("#").Required().Unique(),
					form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Required(),
					form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
					form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
					form.NewDateTimePicker(&o.PlacedAt).Required(),
					form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
				),
				form.NewSection("Status").Icon(schema.IconTruck).WithoutGrow().Schema(
					form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).
						Colors(map[string]schema.Color{
							"pending": schema.ColorWarning, "processing": schema.ColorInfo, "shipped": schema.ColorPrimary,
							"delivered": schema.ColorSuccess, "cancelled": schema.ColorDanger,
						}).
						Icons(map[string]schema.Icon{
							"pending": schema.IconClock, "processing": schema.IconPackage, "shipped": schema.IconTruck,
							"delivered": schema.IconPackageCheck, "cancelled": schema.IconCircleX,
						}).
						Columns(1),
					form.NewDateTimePicker(&o.ShippedAt),
				),
			))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion layouts/section-and-fieldset/1

var panels = halogen.For[models.User]()
