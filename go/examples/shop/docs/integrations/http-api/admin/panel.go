// Package admin holds the panels for "Serve an HTTP API": the admin panel
// with its API, and a panel of the API alone.
package admin

//#region integrations/http-api/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel keeps the team's pages and lets their scripts call the orders at
// /admin/api with a personal access token.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AccessTokens(AccessTokens).
		API(api.New()).
		Resources(Orders(), Customers())
}

//#endregion integrations/http-api/1
