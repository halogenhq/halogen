package admin

//#region integrations/mcp-server/4
import (
	"halogenhq.dev/halogen/mcp"
)

// Server gives each user 60 calls a minute, of which 20 may write.
func Server() *mcp.MCP {
	return mcp.New().
		RateLimit(60).
		WriteRateLimit(20)
}

//#endregion integrations/mcp-server/4
