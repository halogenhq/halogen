package admin

//#region infolists/icon-entry/color-entry-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products shows the colors a product comes in.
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
				form.NewTextInput(&p.Name).Required(),
			)
		}).
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewColorEntry(&p.Colors),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

//#endregion infolists/icon-entry/color-entry-1

var panels = halogen.For[models.User]()
