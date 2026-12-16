// Package policies holds the ability of the Go edition's page "Export
// records" (docs/go/resources/exports.md).
package policies

//#region resources/exports/7
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ExportCustomers lets an admin download the customers, whom the whole team
// lists.
func ExportCustomers() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}
		return auth.Deny("Only an admin exports the customers.")
	}
}

//#endregion resources/exports/7
