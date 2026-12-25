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
		form.NewTextInput(&o.Number).Required(),
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required(),
		form.NewTextInput(&o.ShippingCountry).Required(),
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
		form.NewTextInput(&p.Name).Required(),
		form.NewTextInput(&p.Slug).Required().HintAction(
			action.NewSetClientAction("Generate from name", &p.Slug, &p.Name, schema.DeriveTransformSlug).Link(),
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

func CountryAction(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer").Required(),
		form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100).SuffixAction(action.NewFormAction(UseCustomerCountry{})),
	)
}

//#region forms/form-actions/availability

func availability(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.AuthorizationNotification().
		AuthorizationMessage("Only an admin changes the catalog.")
}

//#endregion forms/form-actions/availability

//#region forms/form-actions/password

func definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Capitalize").RequiresPasswordConfirmation()
}

//#endregion forms/form-actions/password

func CountryRow(o *models.Order) *form.Form {
	return form.New(
		//#region forms/form-actions/visibility
		form.NewActions(action.NewFormAction(UseCustomerCountry{})).
			VisibleWhen(form.Field(&o.CustomerID).Filled()),
		//#endregion forms/form-actions/visibility
	)
}

func NumberAndCopy(o *models.Order) *form.Form {
	//#region forms/form-actions/columns
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewActions(action.NewCopyClientAction("Copy order number", &o.Number)).
			ColumnSpan(1).
			ColumnStart(schema.NewResponsive(2)).
			ColumnOrder(schema.NewResponsive(1)),
	).Columns(2)
	//#endregion forms/form-actions/columns
}
