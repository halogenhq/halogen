package admin

//#region forms/layout/content-9
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// AddressesForm lists the addresses a customer ships to, and explains what
// to add while the list is empty.
func AddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewTextInput(&a.Label).Required(),
				form.NewTextInput(&a.Street).Required(),
				form.NewTextInput(&a.City).Required(),
				form.NewTextInput(&a.Country).Required(),
			}
		}),
		form.NewEmptyState("No address yet").
			Description("Add the address the customer ships to.").
			Icon(schema.IconMapPin).
			VisibleWhen(form.Field(&c.Addresses).Blank()),
	)
}

//#endregion forms/layout/content-9
