package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//#region resources/drafts-and-publishing/several

// FeaturedForm publishes a product, on the home page or without it.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
		form.NewToggle(&p.Featured),
	).SaveButtons(
		form.NewSaveButton("publish").Set(&p.Status, models.ProductStatusActive),
		form.NewSaveButton("feature").
			Label("Publish on the home page").
			Set(&p.Status, models.ProductStatusActive).
			Set(&p.Featured, true),
	)
}

//#endregion resources/drafts-and-publishing/several

//#region resources/drafts-and-publishing/conditions

// StatusForm publishes a draft, and takes any other product off sale.
func StatusForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
	).SaveButtons(
		form.NewSaveButton("publish").
			Set(&p.Status, models.ProductStatusActive).
			VisibleWhen(form.Field(&p.Status).Eq(models.ProductStatusDraft)),
		form.NewSaveButton("take-off-sale").
			Set(&p.Status, models.ProductStatusArchived).
			HiddenWhen(form.Field(&p.Status).Eq(models.ProductStatusDraft)).
			HiddenOn(schema.OperationCreate),
	)
}

//#endregion resources/drafts-and-publishing/conditions

//#region resources/drafts-and-publishing/access

// ReviewedForm leaves the status, and its button, to who may publish.
func ReviewedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).
			EnumOptions(models.ProductStatuses...).
			Grouped().
			EditableFor(policies.PublishProduct),
	).SaveButtons(
		form.NewSaveButton("publish").Set(&p.Status, models.ProductStatusActive),
	)
}

//#endregion resources/drafts-and-publishing/access

//#region resources/drafts-and-publishing/button-access

// ShortcutForm offers the button to who may publish.
func ShortcutForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
	).SaveButtons(
		form.NewSaveButton("publish").
			Set(&p.Status, models.ProductStatusActive).
			VisibleFor(policies.PublishProduct),
	)
}

//#endregion resources/drafts-and-publishing/button-access
