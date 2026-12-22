// Package policies holds the order policy of the page "Resource pages"
// (docs/resources/listing-records.md), with an ability to view.
package policies

//#region resources/pages/view-page-2
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewAnyOrders lets the whole team list the orders.
func ViewAnyOrders() auth.Ability[models.User] {
	return everyone
}

// ViewOrder lets the whole team read any order.
func ViewOrder(*models.Order) auth.Ability[models.User] {
	return everyone
}

// CreateOrder lets the whole team take an order.
func CreateOrder() auth.Ability[models.User] {
	return everyone
}

// UpdateOrder lets an admin change any order, and the rest of the team an
// open one.
func UpdateOrder(order *models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || order.Status.IsOpen())
	}
}

// DeleteOrder lets an admin delete an order.
func DeleteOrder(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes an order.")
	}
}

func everyone(context.Context, *models.User) error {
	return nil
}

//#endregion resources/pages/view-page-2
