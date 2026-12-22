// Package handlers holds the samples for docs/users/profile.md.
package handlers

//#region users-and-access/profile/own-code
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"

	"shop/models"
)

func cancelOrder(ctx context.Context, order *models.Order) error {
	if err := accounts.RequirePasswordConfirmation(ctx); err != nil {
		return err
	}

	return model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled})
}

//#endregion users-and-access/profile/own-code
