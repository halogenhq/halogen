// Package admin holds the samples for docs/users/profile.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel leaves the devices out of the profile.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/profile/without-devices
		Profile(ProfilePage()).
		WithoutDevices()
	//#endregion users-and-access/profile/without-devices
}
