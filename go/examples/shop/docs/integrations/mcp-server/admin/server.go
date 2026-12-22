package admin

//#region integrations/mcp-server/4
import (
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/mcp"
)

// Server gives each user 60 calls a minute, of which 20 may write.
func Server() *mcp.MCP {
	return mcp.New().
		RateLimit(rate.PerMinute(60)).
		WriteRateLimit(rate.PerMinute(20))
}

//#endregion integrations/mcp-server/4
