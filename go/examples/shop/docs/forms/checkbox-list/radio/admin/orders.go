// Package admin holds the forms/checkbox-list examples for Go Shop.
package admin

//#region forms/checkbox-list/radio-1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

var shippingMethods = []models.ShippingMethod{
	models.ShippingMethodStandard, models.ShippingMethodExpress, models.ShippingMethodPickup,
}

func shippingDescriptions() map[string]string {
	descriptions := make(map[string]string)
	for _, method := range shippingMethods {
		descriptions[string(method)] = method.Description()
	}
	return descriptions
}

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
				form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).Descriptions(shippingDescriptions()).
					Default(models.ShippingMethodStandard),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion forms/checkbox-list/radio-1

//#region forms/checkbox-list/radio-3

// Rates builds the order form.
func Rates(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).Options(
			form.Option("standard", "Standard, free over $50"),
			form.Option("express", "Express, $12"),
		),
	)
}

//#endregion forms/checkbox-list/radio-3

//#region forms/checkbox-list/radio-4

// Shipping builds the order form.
func Shipping(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...),
	)
}

//#endregion forms/checkbox-list/radio-4

//#region forms/checkbox-list/radio-5

// Wrapping builds the order form.
func Wrapping(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.GiftWrap).Boolean().Label("Gift wrap").Inline(),
	)
}

//#endregion forms/checkbox-list/radio-5

//#region forms/checkbox-list/radio-6

// Counter builds the order form.
func Counter(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			DefaultFunc(func(ctx context.Context) (models.ShippingMethod, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return models.ShippingMethodStandard, nil
				}
				return models.ShippingMethodPickup, nil
			}),
	)
}

//#endregion forms/checkbox-list/radio-6

//#region forms/checkbox-list/radio-7

// DeliveryTimes builds the order form.
func DeliveryTimes(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).Descriptions(shippingDescriptions()),
	)
}

//#endregion forms/checkbox-list/radio-7

//#region forms/checkbox-list/radio-8

// DeliveryOnly builds the order form.
func DeliveryOnly(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			DisabledOptionsFunc(func(value string) bool { return value == "pickup" }),
	)
}

//#endregion forms/checkbox-list/radio-8

//#region forms/checkbox-list/radio-9

// SingleRow builds the order form.
func SingleRow(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).Inline(),
	)
}

//#endregion forms/checkbox-list/radio-9

//#region forms/checkbox-list/radio-10

// StatusColumns builds the order form.
func StatusColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.Status).EnumOptions(models.OrderStatuses...).Columns(2),
	)
}

//#endregion forms/checkbox-list/radio-10

//#region forms/checkbox-list/radio-11

// DownColumns builds the order form.
func DownColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.Status).EnumOptions(models.OrderStatuses...).
			Columns(2).GridDirection(schema.GridDirectionColumn),
	)
}

//#endregion forms/checkbox-list/radio-11

var panels = halogen.For[models.User]()
