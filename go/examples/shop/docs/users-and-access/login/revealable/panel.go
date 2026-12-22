// Package admin holds the samples for docs/users/login.md.
package admin

//#region users-and-access/login/without-revealable-passwords
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel keeps every password hidden as it is typed.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		WithoutRevealablePasswords()
}

//#endregion users-and-access/login/without-revealable-passwords
