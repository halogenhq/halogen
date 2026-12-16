// Package admin holds the samples of the Go edition's page "FileUpload"
// (docs/go/forms/file-upload.md).
package admin

//#region forms/file-upload/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products writes the products with their photos and their manual.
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
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).
					DeriveFrom(&p.Name, schema.DeriveTransformSlug).
					Required().
					Unique(),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").
					Required(),
				form.NewSection("Media").Schema(
					// The first photo is the cover on the store's pages.
					form.NewFileUpload(&p.Images).
						Image().
						Disk("public").
						Directory("products").
						Reorderable().
						MaxFiles(8).
						PanelLayout(schema.PanelLayoutGrid),
					form.NewFileUpload(&p.Manual).
						Disk("public").
						Directory("manuals").
						AcceptedFileTypes("application/pdf").
						MaxSize(20_480).
						StoreFileNamesIn(&p.ManualName).
						Downloadable(),
					form.NewHidden(&p.ManualName),
				),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/file-upload/1

var panels = halogen.For[models.User]()
