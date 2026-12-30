package admin

//#region forms/select/dependent
import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// regionsOf returns the regions of the customer's country.
func regionsOf(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	switch parents[0] {
	case "Canada":
		return []schema.SelectOption{
			{Value: "ON", Label: "Ontario"},
			{Value: "QC", Label: "Quebec"},
		}, nil
	case "United States":
		return []schema.SelectOption{
			{Value: "CA", Label: "California"},
			{Value: "NY", Label: "New York"},
			{Value: "TX", Label: "Texas"},
		}, nil
	default:
		return nil, nil
	}
}

// AddressForm offers the regions of the chosen country.
func AddressForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewSelect(&c.Region).OptionsFunc(regionsOf, &c.Country),
	)
}

//#endregion forms/select/dependent

//#region forms/select/dependent-fields

// shippingMethods returns the methods for the order's country and gift wrap.
func shippingMethods(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	country, giftWrap := parents[0], parents[1] == "true"
	methods := []schema.SelectOption{{Value: "standard", Label: "Standard"}}
	if !giftWrap {
		methods = append(methods, schema.SelectOption{Value: "express", Label: "Express"})
	}
	if country == "United States" {
		methods = append(methods, schema.SelectOption{Value: "pickup", Label: "Pickup"})
	}

	return methods, nil
}

// ShippingMethodForm offers the methods that the order may ship by.
func ShippingMethodForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.ShippingMethod).
			OptionsFunc(shippingMethods, &o.ShippingCountry, &o.GiftWrap),
	)
}

//#endregion forms/select/dependent-fields

//#region forms/select/dependent-outer-field

// citiesOf returns the cities that the shop ships to in the customer's country.
func citiesOf(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	switch parents[0] {
	case "Canada":
		return []schema.SelectOption{
			{Value: "Montreal", Label: "Montreal"},
			{Value: "Toronto", Label: "Toronto"},
		}, nil
	case "United States":
		return []schema.SelectOption{
			{Value: "Austin", Label: "Austin"},
			{Value: "New York", Label: "New York"},
		}, nil
	default:
		return nil, nil
	}
}

// CityForm offers each address the cities of the customer's country.
func CityForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewSelect(&a.City).OptionsFunc(citiesOf, &c.Country),
			}
		}),
	)
}

//#endregion forms/select/dependent-outer-field
