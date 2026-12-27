package admin

//#region integrations/mcp-server/without-screens
import "halogenhq.dev/halogen/mcp"

// ServerWithoutCards answers in words alone.
func ServerWithoutCards() *mcp.MCP {
	return mcp.New().WithoutScreens()
}

//#endregion integrations/mcp-server/without-screens
