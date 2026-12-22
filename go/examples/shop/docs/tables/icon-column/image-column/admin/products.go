// Package admin holds the samples of the page "ImageColumn"
// (docs/tables/image-column.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lists the products with a stack of their photos.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				//#region tables/icon-column/image-column-1
				table.NewImageColumn(&p.Images).
					Label("Photos").
					Alt("Product photo").
					Disk("public").
					Square().
					Stacked().
					Limit(2),
				//#endregion tables/icon-column/image-column-1
			)
		})
}

var panels = halogen.For[models.User]()
