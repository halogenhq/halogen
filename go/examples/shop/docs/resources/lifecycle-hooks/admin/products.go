package admin

//#region resources/lifecycle-hooks/2
import (
	"context"

	"go.laravel.com/cache"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products takes a deleted product out of the storefront's cached catalog.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		AfterDelete(forgetCatalog).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}

func forgetCatalog(ctx context.Context, _ *models.Product) error {
	return db.AfterCommit(ctx, func(ctx context.Context) error {
		return cache.Forget(ctx, "storefront.catalog")
	})
}

//#endregion resources/lifecycle-hooks/2
