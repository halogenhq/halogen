// Package admin holds the samples of the page "Layout" (docs/forms/layout.md)
// that explain something between the fields.
package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/layout/content-4

// AddressWarningForm warns about the address before a label is bought.
func AddressWarningForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Check the shipping address").
			Description("Confirm the ZIP code before buying a label.").
			Status(schema.StatusWarning),
	)
}

//#endregion forms/layout/content-4

//#region forms/layout/content-5

// GiftForm draws the notice green, with a gift.
func GiftForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").Icon(schema.IconGift).Color(schema.ColorSuccess),
	)
}

//#endregion forms/layout/content-5

//#region forms/layout/content-7

// CopyBelowForm puts a button that copies the order's number below the
// notice.
func CopyBelowForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").FooterActions(action.NewCopyClientAction("Copy number", &o.Number)),
		form.NewTextInput(&o.Number).Required(),
	)
}

//#endregion forms/layout/content-7

//#region forms/layout/content-8

// CopyBesideForm puts the same button at the end of the heading's row.
func CopyBesideForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").ControlActions(action.NewCopyClientAction("Copy number", &o.Number)),
		form.NewTextInput(&o.Number).Required(),
	)
}

//#endregion forms/layout/content-8

//#region forms/layout/content-10

// RefundPolicyForm points out where a refund goes.
func RefundPolicyForm(o *models.Order) *form.Form {
	return form.New(
		form.NewText("Refunds go back to the card the customer paid with.").Color(schema.ColorInfo),
	)
}

//#endregion forms/layout/content-10

//#region forms/layout/content-11

// DeletionForm marks who deletes an order.
func DeletionForm(o *models.Order) *form.Form {
	return form.New(
		form.NewIcon(schema.IconLock).Label("Only an admin deletes an order").Color(schema.ColorWarning),
	)
}

//#endregion forms/layout/content-11

//#region forms/layout/image

// SizeChartForm shows the sizes beside a product.
func SizeChartForm(p *models.Product) *form.Form {
	return form.New(
		form.NewImage("/images/size-chart.png", "The sizes in centimeters").Width(480),
		form.NewDecorativeImage("/images/divider.svg").Width(480).Height(24),
	)
}

//#endregion forms/layout/image

// PackingStepsForm lists the packer's steps.
func PackingStepsForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/layout/content-12
		form.NewUnorderedList(
			"Check every item against the packing slip.",
			"Seal the parcel and print the label.",
		),
		//#endregion forms/layout/content-12
	)
}
