package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/cache"

	"halogenhq.dev/halogen/action"

	"shop/models"
)

// RefreshStorefront clears what the storefront keeps in the cache.
type RefreshStorefront struct{}

// Definition keeps the action's defaults.
func (RefreshStorefront) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

// Authorize lets the admins refresh it.
func (RefreshStorefront) Authorize(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

// Handle clears the cache.
func (RefreshStorefront) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := cache.Forget(ctx, "storefront"); err != nil {
		return nil, err
	}

	return action.Success("The storefront is up to date."), nil
}
