package admin

//#region forms/expressions/live-state
import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ShippingForm offers less for a parcel that leaves the country.
func ShippingForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.ShippingCountry).
			LiveOnBlur().
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				country, ok := state.Get(&o.ShippingCountry)
				abroad := ok && country != "" && country != "United States"
				methods := []schema.SelectOption{{Value: "standard", Label: "Standard"}}
				if !abroad {
					methods = append(methods,
						schema.SelectOption{Value: "express", Label: "Express"},
						schema.SelectOption{Value: "pickup", Label: "Pickup"},
					)
				}
				state.SetOptions(&o.ShippingMethod, methods...)
				state.SetHidden(&o.DeliverAfter, abroad)
				state.SetDisabled(&o.GiftWrap, abroad)
				state.SetRequired(&o.Notes, abroad)

				return nil
			}),
		form.NewSelect(&o.ShippingMethod).Options(
			form.Option("standard", "Standard"),
			form.Option("express", "Express"),
			form.Option("pickup", "Pickup"),
		),
		form.NewTimePicker(&o.DeliverAfter),
		form.NewToggle(&o.GiftWrap),
		form.NewTextarea(&o.Notes),
	)
}

//#endregion forms/expressions/live-state
