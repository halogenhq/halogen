// Package policies holds the abilities of the page "Activity Log"
// (docs/resources/activity-log.md).
package policies

import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
	shop "shop/policies"
)

// ViewPanel lets the whole team into the admin panel.
var ViewPanel = shop.ViewPanel

// ViewActivity lets an admin open the Activity page.
func ViewActivity() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// ExportActivity lets an admin export the Activity page.
func ExportActivity() auth.Ability[models.User] { return ViewActivity() }

//#region resources/activity-log/3

// ViewOrderActivity lets an admin read who changed an order. The staff ship
// orders, but the totals' history is the admins'.
func ViewOrderActivity(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion resources/activity-log/3
