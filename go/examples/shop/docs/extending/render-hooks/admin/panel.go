package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which tells a guest under the login form
// whom to ask for an account.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region extending/render-hooks/2
		RenderHooks(
			LoginHelp(schema.RenderHookLoginFormAfter).
				Props(LoginHelpProps{Contact: "olivia@example.com"}),
		).
		AssetModules(
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("LoginHelp"),
		)
	//#endregion extending/render-hooks/2
}

var panels = halogen.For[models.User]()
