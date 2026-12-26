package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/users-and-access/authorization/policies"
	"shop/models"
)

//#region users-and-access/authorization/named-ability

// ViewCost lets an admin see what the shop pays for a product.
var ViewCost = ability.New("ProductPolicy", "view_cost", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
})

// ViewSupplier lets the staff see who delivers a product that is on sale.
var ViewSupplier = ability.NewRecord("ProductPolicy", "view_supplier", func(_ context.Context, user *models.User, product *models.Product) error {
	return auth.Allow(user.Role == models.RoleAdmin || product.Status == models.ProductStatusActive)
})

// Products shows a product's cost to the users whom ViewCost allows.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextInput(&p.Cost).Prefix("$").MinValue(0).VisibleFor(ViewCost),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion users-and-access/authorization/named-ability
