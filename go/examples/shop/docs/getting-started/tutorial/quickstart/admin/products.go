// Package admin holds the products resource of the page "Quickstart"
// (docs/getting-started/quickstart.md), as make:halogen-resource writes it and
// the page edits it.
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/getting-started/tutorial/quickstart/models"
)

// Products is the product resource: the list that searches and sorts them,
// and the form that writes them.
func Products() *Resource[models.Product] {
	everyone := func(context.Context, *models.User) error { return nil }
	each := func(*models.Product) auth.Ability[models.User] { return everyone }

	return panels.NewResource[models.Product]().
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Policy(Policy[models.Product]{
			ViewAny: func() auth.Ability[models.User] { return everyone },
			Create:  func() auth.Ability[models.User] { return everyone },
			Update:  each,
			Delete:  deleteProduct,
		}).
		Form(productForm).
		Table(productTable)
}

//#region getting-started/quickstart/form

func productForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
		form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
		form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
	)
}

//#endregion getting-started/quickstart/form

//#region getting-started/quickstart/table

func productTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
		table.NewTextColumn(&p.Price).Money("USD").Sortable(),
		table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
	)
}

//#endregion getting-started/quickstart/table

//#region getting-started/quickstart/policy

// deleteProduct lets the team delete a product once it has sold out.
func deleteProduct(product *models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if product.Stock == 0 {
			return nil
		}

		return auth.Deny("Sell out a product before you delete it.")
	}
}

//#endregion getting-started/quickstart/policy

// The panel's package declares these in panel.go, as halogen:install writes it.
var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)
