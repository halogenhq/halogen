package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/expressions/count-gt

// NewslettersForm tells when a customer gets several newsletters.
func NewslettersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewCheckboxList(&c.Newsletters).EnumOptions(models.Newsletters...),
		form.NewCallout("This customer gets several emails a week").
			VisibleWhen(form.Field(&c.Newsletters).CountGt(1)),
	)
}

//#endregion forms/expressions/count-gt

//#region forms/expressions/outer-field

// PostalCodeForm asks a customer in the United States for the code of each address.
func PostalCodeForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSelect(&c.Country).Options(
			form.Option("Canada", "Canada"),
			form.Option("United States", "United States"),
		),
		form.NewRepeater(&c.Addresses).Schema(func(a *models.Address) []form.Component {
			return []form.Component{
				form.NewTextInput(&a.Street),
				form.NewTextInput(&a.PostalCode).
					RequiredWhen(form.Field(&c.Country).Eq("United States")),
			}
		}),
	)
}

//#endregion forms/expressions/outer-field
