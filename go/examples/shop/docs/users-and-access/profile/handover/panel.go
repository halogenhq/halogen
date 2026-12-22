// Package admin holds the samples for docs/users/profile.md.
package admin

//#region users-and-access/profile/hand-over-orders
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel hands the orders of a member who deletes their account to another
// admin.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Profile(ProfilePage()).
		AccountDeletion().
		OnAccountDeletion(handOverOrders)
}

func handOverOrders(ctx context.Context, user *models.User) error {
	admin, err := model.Query[models.User]().
		WhereEq("role", models.RoleAdmin).
		Where("id", "!=", user.ID).
		First(ctx)
	if err != nil {
		return err
	}
	_, err = model.Query[models.Order]().
		WhereEq("user_id", user.ID).
		Update(ctx, db.Values{"user_id": admin.ID})

	return err
}

//#endregion users-and-access/profile/hand-over-orders
