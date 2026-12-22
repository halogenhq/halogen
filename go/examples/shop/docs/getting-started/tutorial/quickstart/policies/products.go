// Package policies holds the products policy of the page "Build your first
// resource" (docs/getting-started/tutorial.md).
package policies

import (
	"context"

	"go.laravel.com/auth"

	"shop/docs/getting-started/tutorial/quickstart/models"
)

//#region getting-started/tutorial/quickstart-4

// everyone allows every user whom the panel admits: the whole team keeps the
// catalog.
func everyone(context.Context, *models.User) error {
	return nil
}

// ViewAnyProducts lets the team list the products.
func ViewAnyProducts() auth.Ability[models.User] {
	return everyone
}

// CreateProduct lets the team add a product.
func CreateProduct() auth.Ability[models.User] {
	return everyone
}

// UpdateProduct lets the team change a product.
func UpdateProduct(*models.Product) auth.Ability[models.User] {
	return everyone
}

// DeleteProduct lets the team delete a product once it has sold out.
func DeleteProduct(product *models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if product.Stock == 0 {
			return nil
		}

		return auth.Deny("Sell out a product before you delete it.")
	}
}

//#endregion getting-started/tutorial/quickstart-4
