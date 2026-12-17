// Package tests holds the tests of the Go edition's page "Test the MCP
// server" (docs/go/testing/mcp.md).
package tests

//#region testing/mcp/1
import (
	"testing"
	"time"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffListTheOrdersWithAReadToken(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withMCP))
	staff := client.Create(factories.User.State(factories.Staff))
	token := halogentest.CreateAccessToken(t, client, "admin", &staff, ai.NewAccessToken{
		Grant:     ai.NewGrant(ai.ScopeRead).Only("orders"),
		ExpiresIn: 30 * 24 * time.Hour,
	})

	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &staff).Token(token)
	mcp.Tools().
		AssertListed("describe-resources", "list-records").
		AssertNotListed("update-record", "run-action")
	mcp.Tool("list-records", map[string]any{"resource": "orders"}).
		AssertOK().
		AssertStructured(map[string]any{"resource": "orders"})
}

//#endregion testing/mcp/1
