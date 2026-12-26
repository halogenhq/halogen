// Package policies holds the products policy of the page "Quickstart"
// (docs/getting-started/quickstart.md), as make:halogen-resource writes it and
// the page edits it.
package policies

import (
	"context"

	"go.laravel.com/auth"

	"shop/docs/getting-started/tutorial/quickstart/models"
)

// ViewAnyProduct says who may list products: every panel user.
func ViewAnyProduct() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// CreateProduct says who may create products: every panel user.
func CreateProduct() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// UpdateProduct says who may change products: every panel user.
func UpdateProduct(*models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

//#region getting-started/quickstart/policy

// DeleteProduct lets every panel user delete a product that has sold out.
func DeleteProduct(product *models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if product.Stock == 0 {
			return nil
		}

		return auth.Deny("Sell out a product before you delete it.")
	}
}

//#endregion getting-started/quickstart/policy
