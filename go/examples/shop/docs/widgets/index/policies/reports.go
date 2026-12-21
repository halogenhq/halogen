// Package policies controls access to revenue in docs/widgets/index.md.
package policies

//#region widgets/index/write-a-widget-5
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewRevenue lets the admins read the shop's revenue.
func ViewRevenue() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion widgets/index/write-a-widget-5
