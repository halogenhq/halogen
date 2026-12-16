// Package admin holds the read-only catalog of the Go edition's page "Lay
// out a table on every screen" (docs/go/tables/layout.md).
package admin

//#region tables/layout/6
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// ReadsCatalogOnly holds for the staff, who read the catalog that only the
// admins change.
func ReadsCatalogOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role != models.RoleAdmin)
	}
}

// Products is the catalog, which the staff read only.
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
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable()).
				ReadOnlyFor(ReadsCatalogOnly)
		})
}

//#endregion tables/layout/6

var panels = halogen.For[models.User]()
