package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/sections/wizard-2

// ReviewFirstForm opens on the review, with the customer's step done.
func ReviewFirstForm(o *models.Order) *form.Form {
	return form.New(form.NewWizard().
		StartOnStep(2).
		CompletedIcon(schema.IconCircleCheck).
		Step(form.NewStep("Customer").Schema(form.NewTextInput(&o.ShippingCountry).Required())).
		Step(form.NewStep("Review").Schema(form.NewTextInput(&o.Total).Required())))
}

//#endregion forms/sections/wizard-2
