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
