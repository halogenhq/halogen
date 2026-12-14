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

//#region resources/edit-page/3

// Products is the catalog, whose save says when the store shows the saved
// version.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		SavedNotificationFunc(func(_ context.Context, product *models.Product) (*halogen.Notification, error) {
			body := product.Name
			if product.Status == models.ProductStatusActive {
				body = product.Name + " is live: the store shows this version."
			}
			return halogen.NewNotification("Product saved").Status(schema.StatusSuccess).Body(body), nil
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion resources/edit-page/3

//#region resources/edit-page/7

// SectionedProducts is the catalog, whose pricing and stock save on their
// own from their section.
func SectionedProducts() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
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

//#endregion resources/edit-page/7
