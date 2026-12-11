// Package policies says what each member of the shop's team may do: the
// whole team enters the admin panel, reads the catalog and looks after the
// customers, and an admin alone changes the catalog and deletes a customer.
package policies

import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the whole team into the admin panel.
func ViewPanel() auth.Ability[models.User] {
	return everyone
}

// ViewAnyProducts lets the whole team list the products.
func ViewAnyProducts() auth.Ability[models.User] {
	return everyone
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

// ViewAnyCategories lets the whole team list the categories.
func ViewAnyCategories() auth.Ability[models.User] {
	return everyone
}

// CreateCategory lets an admin add a category.
func CreateCategory() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateCategory lets an admin change a category.
func UpdateCategory(*models.Category) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteCategory lets an admin delete a category.
func DeleteCategory(*models.Category) auth.Ability[models.User] {
	return keepsCatalog
}

// ViewAnyTags lets the whole team list the tags.
func ViewAnyTags() auth.Ability[models.User] {
	return everyone
}

// CreateTag lets an admin add a tag.
func CreateTag() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateTag lets an admin change a tag.
func UpdateTag(*models.Tag) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteTag lets an admin delete a tag.
func DeleteTag(*models.Tag) auth.Ability[models.User] {
	return keepsCatalog
}

// ViewAnyCustomers lets the whole team list the customers.
func ViewAnyCustomers() auth.Ability[models.User] {
	return everyone
}

// CreateCustomer lets the whole team add a customer.
func CreateCustomer() auth.Ability[models.User] {
	return everyone
}

// UpdateCustomer lets the whole team change a customer.
func UpdateCustomer(*models.Customer) auth.Ability[models.User] {
	return everyone
}

// DeleteCustomer lets an admin delete a customer.
func DeleteCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes a customer.")
	}
}

// everyone allows the whole team.
func everyone(context.Context, *models.User) error {
	return nil
}

// keepsCatalog allows the admins, who keep the catalog.
func keepsCatalog(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin changes the catalog.")
}
