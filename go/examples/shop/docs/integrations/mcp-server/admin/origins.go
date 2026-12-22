package admin

//#region integrations/mcp-server/origins
import "halogenhq.dev/halogen/mcp"

// ServerForChat accepts the pages of a chat site beside the panel's own.
func ServerForChat() *mcp.MCP {
	return mcp.New().AllowedOrigins("https://chat.example.com")
}

//#endregion integrations/mcp-server/origins
