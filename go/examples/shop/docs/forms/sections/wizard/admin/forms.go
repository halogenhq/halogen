// Package admin holds the samples of the page "Sections, Tabs & Wizards"
// (docs/forms/sections.md) about wizards.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/sections/wizard-1

// OrderForm takes an order in two steps.
func OrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewWizard().
			SubmitLabel("Place order").
			Step(form.NewStep("Customer").
				Description("Who the order is for, and where it ships.").
				Icon(schema.IconUser).
				Schema(
					form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer").Required(),
					form.NewTextInput(&o.ShippingCountry).Required(),
				)).
			Step(form.NewStep("Review").Icon(schema.IconReceipt).Columns(2).Schema(
				form.NewTextInput(&o.Number).Prefix("#").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required(),
			)),
	)
}

//#endregion forms/sections/wizard-1

//#region forms/sections/wizard-2

// ReviewFirstForm opens on the review, and lets the user go back at any time.
func ReviewFirstForm(o *models.Order) *form.Form {
	return form.New(
		form.NewWizard().
			SkippableOn(schema.OperationEdit).
			StartOnStep(2).
			CompletedIcon(schema.IconCircleCheck).
			Step(form.NewStep("Customer").Schema(form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer").Required())).
			Step(form.NewStep("Review").Schema(form.NewTextInput(&o.Total).Prefix("$").Required())),
	)
}

//#endregion forms/sections/wizard-2
