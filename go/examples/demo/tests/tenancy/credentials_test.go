package tenancy

import (
	"net/http"
	"strings"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// A token that its user limited to one title: The Forge's digest script,
// which an editor of both titles keeps out of The Anvil, whatever the editor
// may do there.

func TestALimitedTokenFindsNoOtherTitleAndNothingOutsideOne(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, editor := title(t, ctx, "forge"), tests.Staff(t, ctx, models.RoleEditor)
	theirs := create(t, ctx, &models.Post{PublicationID: title(t, ctx, "anvil").ID, UserID: editor.ID, Title: "The Anvil's scoop", Slug: "the-anvils-scoop"})
	api := func(root string, user *models.User) *halogentest.API {
		return halogentest.NewAPI(t, client, "admin", root, user)
	}
	status := func(endpoint string, want int) *webtest.Response {
		t.Helper()
		return halogentest.NewMCP(t, client, "admin", endpoint, editor).OnlyTenants(forge).Call("tools/list", nil).AssertStatus(want)
	}
	api("/admin/anvil/api", editor).Get("posts", theirs.ID).AssertOK()

	// The Anvil answers as it does to a writer who doesn't work there, so the token tells nothing of it.
	refused := api("/admin/anvil/api", editor).OnlyTenants(forge).Get("posts", theirs.ID)
	halogentest.AssertProblemStatus(t, refused, http.StatusNotFound)
	notTheirs := api("/admin/anvil/api", tests.Staff(t, ctx, models.RoleAuthor)).Get("posts", theirs.ID)
	halogentest.AssertProblemStatus(t, notTheirs, http.StatusNotFound)
	if refused.Body != notTheirs.Body {
		t.Errorf("the token's refusal %s isn't a stranger's %s", refused.Body, notTheirs.Body)
	}
	status("/admin/anvil/mcp", http.StatusNotFound)

	api("/admin/forge/api", editor).OnlyTenants(forge).Index("posts").AssertOK()
	status("/admin/forge/mcp", http.StatusOK)

	// The MCP server outside the titles, where the staff and the venues of both are, is in none of them.
	outside := status("/admin/mcp", http.StatusForbidden)
	if !strings.Contains(outside.Body, "limited to some tenants") {
		t.Errorf("the refusal doesn't say why: %s", outside.Body)
	}
	halogentest.NewMCP(t, client, "admin", "/admin/mcp", editor).Call("tools/list", nil).AssertOK()
}
