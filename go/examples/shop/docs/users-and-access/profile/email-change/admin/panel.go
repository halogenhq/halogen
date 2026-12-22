// Package admin holds the samples for docs/users/profile.md.
package admin

//#region users-and-access/profile/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets staff verify a replacement address from their profile.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		EmailChangeVerification().
		Profile(ProfilePage())
}

//#endregion users-and-access/profile/3
