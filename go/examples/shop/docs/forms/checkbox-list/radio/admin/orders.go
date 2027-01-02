// Package admin holds the samples of the page "Radio" (docs/forms/radio.md).
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/checkbox-list/radio-4

var shippingMethods = []models.ShippingMethod{
	models.ShippingMethodStandard, models.ShippingMethodExpress, models.ShippingMethodPickup,
}

// Shipping offers every shipping method.
func Shipping(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...),
	)
}

//#endregion forms/checkbox-list/radio-4

//#region forms/checkbox-list/radio-5

// Wrapping asks whether the order is a gift.
func Wrapping(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.GiftWrap).Boolean().Label("Gift wrap").Inline(),
	)
}

//#endregion forms/checkbox-list/radio-5

//#region forms/checkbox-list/radio-dependent

// methodsFor returns the methods for the order's country. A customer
// collects an order from the counter in New York.
func methodsFor(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	methods := []schema.SelectOption{
		{Value: "standard", Label: "Standard"},
		{Value: "express", Label: "Express"},
	}
	if parents[0] == "United States" {
		methods = append(methods, schema.SelectOption{Value: "pickup", Label: "Pickup"})
	}

	return methods, nil
}

// ShippingByCountry offers the methods for the chosen country.
func ShippingByCountry(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.ShippingCountry).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewRadio(&o.ShippingMethod).OptionsFunc(methodsFor, &o.ShippingCountry),
	)
}

//#endregion forms/checkbox-list/radio-dependent

//#region forms/checkbox-list/radio-default

// StandardFirst ships an order by the standard method unless told otherwise.
func StandardFirst(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			Default(models.ShippingMethodStandard),
	)
}

//#endregion forms/checkbox-list/radio-default

//#region forms/checkbox-list/radio-6

// Counter starts a staff member on pickup, since they take the phone
// orders at the counter.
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

func shippingDescriptions() map[string]string {
	descriptions := make(map[string]string)
	for _, method := range shippingMethods {
		descriptions[string(method)] = method.Description()
	}
	return descriptions
}

// DeliveryTimes says how long each method takes.
func DeliveryTimes(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).Descriptions(shippingDescriptions()),
	)
}

//#endregion forms/checkbox-list/radio-7

//#region forms/checkbox-list/radio-cards

// MethodCards draws each method as a card with its icon.
func MethodCards(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			Descriptions(shippingDescriptions()).
			Cards().
			EnumIcons(shippingMethods...),
	)
}

//#endregion forms/checkbox-list/radio-cards

//#region forms/checkbox-list/radio-8

// DeliveryOnly takes no pickup while the counter is closed.
func DeliveryOnly(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "pickup" }),
	)
}

//#endregion forms/checkbox-list/radio-8

//#region forms/checkbox-list/radio-9

// SingleRow shows the methods beside each other.
func SingleRow(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).Inline(),
	)
}

//#endregion forms/checkbox-list/radio-9

//#region forms/checkbox-list/radio-10

// StatusColumns shows the statuses in two columns.
func StatusColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.Status).EnumOptions(models.OrderStatuses...).Columns(2),
	)
}

//#endregion forms/checkbox-list/radio-10

//#region forms/checkbox-list/radio-11

// DownColumns fills the first column before the second.
func DownColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.Status).EnumOptions(models.OrderStatuses...).
			Columns(2).GridDirection(schema.GridDirectionColumn),
	)
}

//#endregion forms/checkbox-list/radio-11
