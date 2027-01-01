package admin

//#region integrations/mcp-server/instructions
import "halogenhq.dev/halogen/mcp"

// ServerWithInstructions tells each app how the store works.
func ServerWithInstructions() *mcp.MCP {
	return mcp.New().Instructions("An order ships once it is paid. A product runs low under ten units in stock.")
}

//#endregion integrations/mcp-server/instructions
