// Package admin holds the samples for docs/users-and-access/profile.md.
package admin

//#region users-and-access/profile/3
//#region users-and-access/profile/email-change-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets staff verify a replacement address from their profile.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		EmailChangeVerification().Profile(ProfilePage())
}

//#endregion users-and-access/profile/email-change-1
//#endregion users-and-access/profile/3
