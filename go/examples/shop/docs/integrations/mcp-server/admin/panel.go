// Package admin holds the panel for "Serve an MCP server".
package admin

//#region integrations/mcp-server/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team's AI clients call it at /admin/mcp with a personal
// access token.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AccessTokens(AccessTokens).
		MCP(mcp.New()).
		DatabaseNotifications(Notifications).
		Resources(Orders(), Customers(), OrderItems(), Products(), Categories(), Tags())
}

//#endregion integrations/mcp-server/1
