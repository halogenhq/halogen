// Package tests holds the tests of the Go edition's page "Test the assistant"
// (docs/go/testing/assistant.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen/assistant"

	"shop/admin"
	mcpserver "shop/docs/integrations/mcp-server/admin"
)

// withAssistant serves the admin panel of "Serve an MCP server", whose
// orders AI reads, ships and deletes, with the assistant on.
func withAssistant(_ testing.TB, options *laravel.Options) {
	options.Packages[len(options.Packages)-1] = mcpserver.Panel().
		Conversations(admin.Conversations).
		Assistant(assistant.New())
}
