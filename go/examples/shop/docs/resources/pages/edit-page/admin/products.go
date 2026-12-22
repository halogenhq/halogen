package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose save says when the store shows the saved
// version.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		//#region resources/pages/edit-page-3
		SavedNotificationFunc(func(_ context.Context, product *models.Product) (*halogen.Notification, error) {
			return Saved(product.Name, product.Status == models.ProductStatusActive), nil
		}).
		//#endregion resources/pages/edit-page-3
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#region resources/editing-records/message

// Saved tells the team when the product is visible in the store.
func Saved(name string, active bool) *halogen.Notification {
	body := name
	if active {
		body += " is live in the store."
	}
	return halogen.NewNotification("Product saved").Status(schema.StatusSuccess).Body(body)
}

//#endregion resources/editing-records/message

//#region resources/pages/edit-page-7

// SectionedProducts is the catalog, whose pricing and stock save on their
// own from their section.
func SectionedProducts() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewSection("Details").Schema(
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewRichEditor(&p.Description),
				),
				form.NewSection("Pricing & inventory").
					Columns(2).
					FooterActions(action.NewSaveSectionAction()).
					Schema(
						form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
						form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
					),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion resources/pages/edit-page-7
