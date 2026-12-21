// Package admin holds the account deletion for "Provide a profile and account
// page".
package admin

//#region users-and-access/profile/delete-account-panel
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// DeleteOwnAccount lets the staff leave on their own: an admin's account
// closes once another admin takes the catalog over.
var DeleteOwnAccount = ability.New("AccountPolicy", "delete_own_account", func(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return auth.Deny("Ask another admin to close your account.")
	}

	return nil
})

// Panel lets the team delete their accounts from their profile. The orders
// that a member took by phone stay, and the taker's foreign key empties with
// the user's row.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Profile(ProfilePage()).
		AccountDeletionFor(DeleteOwnAccount)
}

//#endregion users-and-access/profile/delete-account-panel
