// Package admin holds the forms/toggle examples for Go Shop.
package admin

//#region forms/toggle/checkbox-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders returns the shop's order resource.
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
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20).Unique(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				form.NewCheckbox(&o.GiftWrap).HelperText("Ships without its prices on the packing slip."),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion forms/toggle/checkbox-1

//#region forms/toggle/checkbox-3

// WrappedByDefault builds the order form.
func WrappedByDefault(o *models.Order) *form.Form {
	return form.New(
		form.NewCheckbox(&o.GiftWrap).Default(true),
	)
}

//#endregion forms/toggle/checkbox-3

var panels = halogen.For[models.User]()
