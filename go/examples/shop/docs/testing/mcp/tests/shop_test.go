package tests

import (
	"testing"

	laravel "go.laravel.com"

	"shop/admin"
	mcpserver "shop/docs/integrations/mcp-server/admin"
)

// withMCP serves the admin panel of "Serve an MCP server" in place of Shop's,
// whose orders the team's AI clients read, ship and delete.
func withMCP(_ testing.TB, options *laravel.Options) {
	options.Packages[len(options.Packages)-1] = admin.ContentLocales(mcpserver.Panel())
}
