// Package policies holds the supplier policy of the Go edition's page
// "Relation managers" (docs/go/resources/relation-managers.md).
package policies

import (
	"context"

	"go.laravel.com/auth"

	"shop/docs/resources/relation-managers/models"
	shop "shop/models"
)

// ViewAnySuppliers lets the whole team list the suppliers.
func ViewAnySuppliers() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// CreateSupplier lets an admin add a supplier.
func CreateSupplier() auth.Ability[models.User] {
	return admins
}

// UpdateSupplier lets an admin change a supplier.
func UpdateSupplier(*models.Supplier) auth.Ability[models.User] {
	return admins
}

// DeleteSupplier lets an admin delete a supplier.
func DeleteSupplier(*models.Supplier) auth.Ability[models.User] {
	return admins
}

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == shop.RoleAdmin)
}
