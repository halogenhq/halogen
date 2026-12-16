package admin

//#region resources/lifecycle-hooks/2
import (
	"context"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products deletes a product's photos with the product.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		AfterDelete(deleteImages).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}

func deleteImages(ctx context.Context, product *models.Product) error {
	if product.Images == nil {
		return nil
	}
	disk := storage.From(ctx).Disk("public")
	for _, path := range product.Images.V {
		if err := disk.Delete(ctx, path); err != nil {
			return err
		}
	}

	return nil
}

//#endregion resources/lifecycle-hooks/2
