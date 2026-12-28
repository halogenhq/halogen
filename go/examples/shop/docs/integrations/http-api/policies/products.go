// Package policies holds the ability for "HTTP API".
package policies

import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewProduct lets the whole team read a product on sale, and an admin a draft too.
func ViewProduct(product *models.Product) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || product.Status == models.ProductStatusActive)
	}
}
