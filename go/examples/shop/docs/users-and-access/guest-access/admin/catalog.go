// Package admin holds the catalog that guests read, of the Go edition's page
// "Open pages to guests" (docs/go/users-and-access/guest-access.md).
package admin

//#region users-and-access/guest-access/1
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

func isAdmin(user *models.User) bool {
	return user != nil && user.Role == models.RoleAdmin
}

// Catalog is what anyone may read of the catalog: the active products,
// logged in or not, and every product for an admin.
func Catalog() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Slug("catalog").
		Policy(halogen.Policy[models.Product, models.User]{
			Owner: "CatalogPolicy",
			GuestViewAny: func() auth.GuestAbility[models.User] {
				return func(context.Context, *models.User) error { return nil }
			},
			GuestView: func(product *models.Product) auth.GuestAbility[models.User] {
				return func(_ context.Context, user *models.User) error {
					return auth.Allow(isAdmin(user) || product.Status == models.ProductStatusActive)
				}
			},
			Create: policies.CreateProduct,
			Update: policies.UpdateProduct,
			Delete: policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		// Guests and the staff read the active products; admins see every
		// product.
		QueryFunc(func(_ context.Context, query *model.Builder[models.Product], user *models.User) *model.Builder[models.Product] {
			if isAdmin(user) {
				return query
			}
			return query.WhereEq("status", models.ProductStatusActive)
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&p.Name),
				entries.NewRelationshipTextEntry(&p.Category, "name").Label("Category"),
				entries.NewTextEntry(&p.Price).Money("USD"),
				entries.NewTextEntry(&p.Description).HTML(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable().Sortable(),
				table.NewRelationshipTextColumn(&p.Category, "name").Label("Category"),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
			)
		})
}

// Panel opens the catalog to guests.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		GuestAccess().
		Resources(Catalog())
}

//#endregion users-and-access/guest-access/1

var panels = halogen.For[models.User]()
