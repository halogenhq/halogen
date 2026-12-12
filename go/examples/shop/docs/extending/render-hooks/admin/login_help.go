// Package admin holds the note under the login form and the panel that
// registers it of the Go edition's page "Insert content with render hooks"
// (docs/go/extending/render-hooks.md).
package admin

//#region extending/render-hooks/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// LoginHelpProps is what the note under the login form receives, which
// resources/js/halogen/login-help.schema.json describes.
type LoginHelpProps struct {
	// Contact is where a member of the team asks for an account.
	Contact string `json:"contact"`
}

// LoginHelp returns the render hook in which the LoginHelp component of the
// asset module renders, such as LoginHelp(schema.RenderHookLoginFormAfter).
func LoginHelp(hook schema.RenderHook) *halogen.RenderHook[models.User] {
	return halogen.NewRenderHook[models.User](hook, "LoginHelp")
}

//#endregion extending/render-hooks/1
