package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/field-basics/form-actions-3

// OrderActionsForm shows a row of actions among the order's fields: one
// that the server runs, and one that the browser runs alone.
func OrderActionsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewActions(
			action.NewFormAction(UseCustomerCountry{}),
			action.NewCopyClientAction("Copy order number", &o.Number),
		),
	)
}

//#endregion forms/field-basics/form-actions-3

//#region forms/field-basics/form-actions-4

// SlugForm fills the slug from the product's name, in the browser.
func SlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Slug).HintAction(
			action.NewSetClientAction("Generate from name", &p.Slug, &p.Name, schema.DeriveTransformSlug),
		),
	)
}

//#endregion forms/field-basics/form-actions-4

//#region forms/field-basics/form-actions-5

// SKUForm copies the product's SKU from a button in its box.
func SKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).SuffixAction(action.NewCopyClientAction("Copy SKU", &p.SKU).Icon(schema.IconCopy)),
	)
}

//#endregion forms/field-basics/form-actions-5
