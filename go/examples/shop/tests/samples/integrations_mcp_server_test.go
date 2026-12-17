package samples

import (
	"testing"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	mcpserver "shop/docs/integrations/mcp-server/admin"
	"shop/models"
)

func TestAClientShipsAnOrderAndNeverReadsItsNotes(t *testing.T) {
	client := client(t, admin.ContentLocales(mcpserver.Panel()))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Notes = new("Leave at the door") })
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &staff).Scopes(ai.ScopeRead, ai.ScopeActions)

	read := mcp.Tool("get-record", map[string]any{"resource": "orders", "key": order.Number}).AssertOK()
	read.AssertStructured(map[string]any{"attributes": map[string]any{"number": order.Number}}).AssertDontSee("Leave at the door")
	mcp.Tool("run-action", map[string]any{"resource": "orders", "action": "mark-as-shipped", "keys": []string{order.Number}}).AssertOK()
	if status := client.Find[models.Order](order.ID).Status; status != models.OrderStatusShipped {
		t.Errorf("the order is %s", status)
	}
}

func TestTheServerTakesTwentyWritesAMinute(t *testing.T) {
	client := client(t, admin.ContentLocales(mcpserver.Panel()).MCP(mcpserver.Server())).FreezeSecond()
	staff := client.Create(factories.User.State(factories.Staff))
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &staff).Scopes(ai.ScopeRead, ai.ScopeActions)
	run := func() *halogentest.MCPToolResult {
		return mcp.Tool("run-action", map[string]any{"resource": "orders", "action": "unknown", "keys": []string{"1"}})
	}

	for range 20 {
		run().AssertToolError("not_found")
	}
	run().AssertToolError("rate_limited")
	mcp.Tool("list-records", map[string]any{"resource": "orders"}).AssertOK()
}
