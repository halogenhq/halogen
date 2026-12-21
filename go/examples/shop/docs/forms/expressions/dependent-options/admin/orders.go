package admin

//#region forms/expressions/dependent-options-3
import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ShippingForm offers the ways an order ships, which its country and its
// gift wrap decide.
func ShippingForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
		form.NewToggle(&o.GiftWrap),
		form.NewSelect(&o.ShippingMethod).
			OptionsFunc(shippingMethods, &o.ShippingCountry, &o.GiftWrap).
			Required(),
	)
}

// shippingMethods offers express to the orders that need no wrapping, and
// pickup to those within the United States.
func shippingMethods(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	country, giftWrap := parents[0], parents[1] == "true"
	methods := []models.ShippingMethod{models.ShippingMethodStandard}
	if !giftWrap {
		methods = append(methods, models.ShippingMethodExpress)
	}
	if country == "United States" {
		methods = append(methods, models.ShippingMethodPickup)
	}
	options := make([]schema.SelectOption, len(methods))
	for i, method := range methods {
		options[i] = schema.SelectOption{Value: string(method), Label: method.Label()}
	}

	return options, nil
}

//#endregion forms/expressions/dependent-options-3
