// Package policies holds the products' policy of the Go edition's page
// "Authorize a resource" (docs/go/resources/authorization.md).
package policies

//#region resources/authorization/1
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewAnyProducts lets the whole team list the products.
func ViewAnyProducts() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// CreateProduct lets an admin add a product.
func CreateProduct() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateProduct lets an admin change a product.
func UpdateProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteProduct lets an admin delete a product.
func DeleteProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// keepsCatalog allows the admins, who keep the catalog.
func keepsCatalog(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin changes the catalog.")
}

//#endregion resources/authorization/1
