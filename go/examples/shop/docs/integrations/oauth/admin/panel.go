// Package admin holds the panel for "Connect clients with OAuth".
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team connect AI clients and scripts to its MCP server and its HTTP API.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region integrations/oauth/1
		OAuth(OAuth).
		MCP(mcp.New()).
		API(api.New())
	//#endregion integrations/oauth/1
}
