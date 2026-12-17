// Package admin holds the samples of the Go edition's page "Scope the
// records a user sees" (docs/go/resources/scoping.md).
package admin

//#region resources/scoping/1
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose archived products are the admins' to see:
// to the staff they don't exist.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Product], user *models.User) *model.Builder[models.Product] {
			if user.Role == models.RoleAdmin {
				return query
			}
			return query.Where("status", "!=", models.ProductStatusArchived)
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion resources/scoping/1

var panels = halogen.For[models.User]()
