package admin

//#region integrations/mcp-server/4
import (
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/mcp"
)

// Server lets a client write a record or run an action 20 times a minute.
func Server() *mcp.MCP {
	return mcp.New().WriteRateLimit(rate.PerMinute(20))
}

//#endregion integrations/mcp-server/4
