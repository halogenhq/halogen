// Package admin holds the samples of the page "Transform values on the way in
// and out" (docs/forms/conditional-fields.md) that a panel's package
// holds.
package admin

//#region forms/expressions/transforming-values-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form fills a product's slug from its name
// until the user edits the slug.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).
					DeriveFrom(&p.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Unique(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/expressions/transforming-values-1

var panels = halogen.For[models.User]()
