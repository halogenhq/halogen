// Package erase removes a user with what the panels keep about them, for
// docs/production/personal-data.md.
package erase

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

// #region production/personal-data/forget-user

// Erase deletes a user, and what the panels keep about them.
func Erase(ctx context.Context, user *models.User) error {
	if _, err := halogen.ForgetUser[models.User](ctx, user.AuthIdentifier()); err != nil {
		return err
	}

	return model.Delete(ctx, user)
}

//#endregion production/personal-data/forget-user
