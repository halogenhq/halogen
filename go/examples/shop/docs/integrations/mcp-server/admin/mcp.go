package admin

//#region integrations/mcp-server/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/mcp"

	"shop/models"
)

// WithMCP lets the team's AI apps call the panel at /admin/mcp with an access
// token.
func WithMCP(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.AccessTokens(AccessTokens).MCP(mcp.New())
}

//#endregion integrations/mcp-server/1
