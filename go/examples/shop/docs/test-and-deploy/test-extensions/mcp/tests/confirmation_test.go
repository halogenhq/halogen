package tests

//#region test-and-deploy/test-extensions/mcp-2
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestDeletingAnOrderAsksTheAdminFirst(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withMCP))
	admin := client.Create(factories.User)
	order := client.Create(factories.Order)
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &admin).
		Scopes(ai.ScopeRead, ai.ScopeDelete)
	arguments := map[string]any{"resource": "orders", "key": order.Number}

	asked := mcp.Tool("delete-record", arguments)
	asked.AssertInputRequired()
	mcp.Decline(asked).AssertToolError("cancelled")
	client.AssertModelExists(&order)

	asked = mcp.Tool("delete-record", arguments)
	mcp.Accept(asked).AssertOK()
	client.AssertModelMissing(&order)
	mcp.Accept(asked).AssertToolError("invalid_confirmation")
}

//#endregion test-and-deploy/test-extensions/mcp-2
