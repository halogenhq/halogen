package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/layout/content-2

// AddressCheckForm asks the team to check the address.
func AddressCheckForm(o *models.Order) *form.Form {
	return form.New(form.NewCallout("Check the shipping address"))
}

//#endregion forms/layout/content-2

//#region forms/layout/content-3

// GiftOrderForm tells the packer what a gift's parcel leaves out.
func GiftOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").Description("Leave the price off the packing slip."),
	)
}

//#endregion forms/layout/content-3

//#region forms/layout/content-4

// AddressWarningForm makes the address check a warning.
func AddressWarningForm(o *models.Order) *form.Form {
	return form.New(form.NewCallout("Check the shipping address").Status(schema.StatusWarning))
}

//#endregion forms/layout/content-4

//#region forms/layout/content-5

// GiftIconForm puts a gift beside the notice's heading.
func GiftIconForm(o *models.Order) *form.Form {
	return form.New(form.NewCallout("Gift order").Icon(schema.IconGift))
}

//#endregion forms/layout/content-5

//#region forms/layout/content-6

// GreenGiftForm colors the notice green.
func GreenGiftForm(o *models.Order) *form.Form {
	return form.New(form.NewCallout("Gift order").Color(schema.ColorSuccess))
}

//#endregion forms/layout/content-6

//#region forms/layout/content-7

// CopyBelowForm puts a button that copies the order's number below the
// notice.
func CopyBelowForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").FooterActions(action.NewCopyClientAction("Copy number", &o.Number)),
	)
}

//#endregion forms/layout/content-7

//#region forms/layout/content-8

// CopyBesideForm puts the same button at the end of the heading's row.
func CopyBesideForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCallout("Gift order").ControlActions(action.NewCopyClientAction("Copy number", &o.Number)),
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

// DeletionForm marks who deletes an order.
func DeletionForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/layout/content-11
		form.NewIcon(schema.IconLock).Label("Only an admin deletes an order"),
		//#endregion forms/layout/content-11
	)
}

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
