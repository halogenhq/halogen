package tenancy

import (
	"net/http"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The titles through the newsroom's MCP server: under The Forge's URL,
// /admin/forge/mcp, an agent reaches The Forge's records alone, and a staff
// member's agent reaches no title that they don't work for.

func TestAnEditorsAgentAtTheForgeFindsNoPostOfTheAnvil(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil, writer := title(t, ctx, "forge"), title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleAuthor)
	// The editor works for both titles, so the endpoint's alone tells them
	// apart.
	editor := tests.Staff(t, ctx, models.RoleEditor)
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", editor)
	listed := func() *halogentest.MCPToolResult {
		return mcp.Tool("list-records", map[string]any{"resource": "posts", "per_page": 50}).AssertOK()
	}
	count := func(page *halogentest.MCPToolResult) int {
		return page.Structured[struct {
			Count int `json:"count"`
		}]().Count
	}
	before := count(listed())
	ours := create(t, ctx, &models.Post{PublicationID: forge.ID, UserID: writer.ID, Title: "Async traits, a year on", Slug: "async-traits-a-year-on"})
	theirs := create(t, ctx, &models.Post{PublicationID: anvil.ID, UserID: writer.ID, Title: "Forging in the cold", Slug: "forging-in-the-cold"})

	mcp.Tool("get-record", map[string]any{"resource": "posts", "key": theirs.ID}).AssertToolError("not_found")
	mcp.Tool("get-record", map[string]any{"resource": "posts", "key": ours.ID}).AssertOK().
		AssertStructured(map[string]any{"title": "Async traits, a year on"})
	if page := listed(); count(page) != before+1 || strings.Contains(page.Text(), "Forging in the cold") {
		t.Errorf("the list holds %d posts after %d: %s", count(page), before, page.Text())
	}
	halogentest.NewMCP(t, client, "admin", "/admin/anvil/mcp", editor).
		Tool("get-record", map[string]any{"resource": "posts", "key": theirs.ID}).AssertOK()

	// The Anvil's URL refuses a writer of The Forge's agent, as the panel
	// refuses the writer its pages.
	halogentest.NewMCP(t, client, "admin", "/admin/anvil/mcp", writer).Call("tools/list", nil).AssertStatus(http.StatusNotFound)
}
