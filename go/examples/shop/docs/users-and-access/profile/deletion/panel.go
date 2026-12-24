// Package admin holds the samples for docs/users/profile.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets every team member delete their account.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/profile/account-deletion
		Profile(ProfilePage()).
		AccountDeletion()
	//#endregion users-and-access/profile/account-deletion
}
