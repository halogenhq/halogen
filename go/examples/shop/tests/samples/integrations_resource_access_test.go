package samples

import (
	"fmt"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	resourceaccess "shop/docs/integrations/resource-access/admin"
	"shop/models"
)

func TestAClientRestocksByTheCarton(t *testing.T) {
	client := client(t, admin.ForProducts(resourceaccess.Panel()))
	member := client.Create(factories.User)
	product := client.Create(factories.Product, func(p *models.Product) { p.Stock = 5 })
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &member).Scopes(ai.ScopeRead, ai.ScopeActions)

	mcp.Tool("run-action", map[string]any{"resource": "products", "action": "restock", "keys": []string{product.Slug}, "input": map[string]any{"cartons": 2}}).AssertOK()
	if stock := client.Find[models.Product](product.ID).Stock; stock != 29 {
		t.Errorf("the product has %d units", stock)
	}
	mcp.Tool("list-records", map[string]any{"resource": "customers"}).AssertToolError("not_found")
}

func TestAClientTagsAProduct(t *testing.T) {
	client := client(t, admin.ForProducts(resourceaccess.TagsPanel()))
	member := client.Create(factories.User)
	product := client.Create(factories.Product)
	tag := &models.Tag{Name: "Gift idea", Slug: "gift-idea"}
	if err := model.Create(client.Context(), tag); err != nil {
		t.Fatal(err)
	}
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &member).Scopes(ai.ScopeRead, ai.ScopeWrite)

	mcp.Tool("run-action", map[string]any{"resource": "products", "action": "attach", "relationship": "tags", "record": product.Slug, "keys": []string{fmt.Sprint(tag.ID)}}).AssertOK()
}
