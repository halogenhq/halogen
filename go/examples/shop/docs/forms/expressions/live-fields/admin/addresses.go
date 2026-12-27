package admin

//#region forms/expressions/fill-items
import (
	"context"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// AddressesForm gives the customer's country to the addresses without one.
func AddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Country).
			Required().
			LiveOnBlur().
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				country, _ := state.Get(&c.Country)
				for _, address := range state.Items(&c.Addresses.V) {
					if address.Country == "" {
						state.Set(&address.Country, country)
					}
				}

				return nil
			}),
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewTextInput(&a.Label).Required(),
				form.NewTextInput(&a.Street).Required(),
				form.NewTextInput(&a.City).Required(),
				form.NewTextInput(&a.Country).Required(),
			}
		}),
	)
}

//#endregion forms/expressions/fill-items
