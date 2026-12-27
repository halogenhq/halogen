// Package admin holds the samples of the page "Drafts & Publishing"
// (docs/resources/drafts-and-publishing.md).
package admin

//#region resources/drafts-and-publishing/publish
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose drafts a button publishes.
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
				form.NewTextarea(&p.Description).RequiredIf(&p.Status, models.ProductStatusActive),
				form.NewToggleButtons(&p.Status).
					EnumOptions(models.ProductStatuses...).
					Default(models.ProductStatusDraft).
					Grouped(),
			).SaveButtons(
				form.NewSaveButton("publish").Set(&p.Status, models.ProductStatusActive),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewTextColumn(&p.Status).Badge(),
			)
		})
}

//#endregion resources/drafts-and-publishing/publish

var panels = halogen.For[models.User]()
