package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/event"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/database/factories"
	mcpserver "shop/docs/integrations/mcp-server/admin"
	"shop/docs/integrations/mcp-server/listeners"
	"shop/models"
	"shop/tests"
)

func TestAClientShipsAnOrderAndNeverReadsItsNotes(t *testing.T) {
	client := client(t, admin.ForProducts(mcpserver.Panel()))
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
	client := client(t, admin.ForProducts(mcpserver.Panel()).MCP(mcpserver.Server())).FreezeSecond()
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

func TestTheTeamHearsOfALargeRead(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Listeners = listeners.All
	}))
	read := halogen.AIToolCalled{Panel: "/admin", Actor: "1", Origin: halogen.Origin{Kind: schema.ActivityOriginKindMCP, Client: "Claude"}, Tool: "list-records", Resource: "orders", Records: 50, Outcome: halogen.AIToolOutcomeAnswered}
	if err := event.Dispatch(client.Context(), read); err != nil {
		t.Fatal(err)
	}
}
