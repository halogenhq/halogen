// Package policies lets the team maintain the catalog before the roles chapter.
package policies

import (
	"go.laravel.com/auth"

	"shop/models"
	"shop/policies"
)

var everyone = policies.ViewPanel()

//#region getting-started/tutorial/products-5

// ViewAnyProducts lets the whole team list the products.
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

// DeleteProduct lets the team delete a product.
func DeleteProduct(*models.Product) auth.Ability[models.User] {
	return everyone
}

//#endregion getting-started/tutorial/products-5

//#region getting-started/tutorial/products-6

// ViewAnyCategories lets the whole team list the categories.
func ViewAnyCategories() auth.Ability[models.User] {
	return everyone
}

// CreateCategory lets the team add a category.
func CreateCategory() auth.Ability[models.User] {
	return everyone
}

// UpdateCategory lets the team change a category.
func UpdateCategory(*models.Category) auth.Ability[models.User] {
	return everyone
}

// DeleteCategory lets the team delete a category.
func DeleteCategory(*models.Category) auth.Ability[models.User] {
	return everyone
}

//#endregion getting-started/tutorial/products-6
