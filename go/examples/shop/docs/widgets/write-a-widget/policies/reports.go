// Package policies holds what the dashboards show to whom, of the Go
// edition's page "Write a widget" (docs/go/widgets/write-a-widget.md).
package policies

//#region widgets/write-a-widget/5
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

//#endregion widgets/write-a-widget/5
