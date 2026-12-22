// Package admin holds the panel for "MCP Server".
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

//#region integrations/mcp-server/1

// WithMCP lets the team's AI apps call the panel at /admin/mcp with an access
// token.
func WithMCP(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.AccessTokens(AccessTokens).MCP(mcp.New())
}

//#endregion integrations/mcp-server/1

// Panel serves Shop's resources to the AI apps, for the tests that boot it.
func Panel() *halogen.Panel[models.User] {
	return WithMCP(halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		Resources(Orders(), Customers(), OrderItems(), Products(), Categories(), Tags()))
}
