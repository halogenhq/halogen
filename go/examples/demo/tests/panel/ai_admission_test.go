package panel

import (
	"context"
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"

	"demo/admin"
	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

// withDesk returns The Forge's options with a second panel over its staff and its credentials, /desk, which lets the
// editors in alone, and whose API takes 3 calls a minute, 1 of which writes. The admin panel itself admits every staff
// member.
func withDesk() laravel.Options {
	options := bootstrap.Options()
	editors := func() auth.Ability[models.User] {
		return func(_ context.Context, user *models.User) error {
			if !user.Role.CanEdit() {
				return auth.Deny("The desk is the editors'.")
			}

			return nil
		}
	}
	options.Packages = append(options.Packages, halogen.NewPanel("desk", editors).
		Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(admin.AccessTokens).OAuth(admin.OAuth).MCP(mcp.New()).
		API(api.New().RateLimit(rate.PerMinute(3)).WriteRateLimit(rate.PerMinute(1))))

	return options
}

func callMCP(client *laraveltest.Client, panel, bearer string) *webtest.Response {
	return client.NewBrowser().WithToken(bearer).PostJSON("/"+panel+"/mcp", map[string]any{"jsonrpc": "2.0", "id": 1, "method": "tools/list"})
}

func TestACredentialOpensNoPanelThatDeniesItsUser(t *testing.T) {
	client := tests.NewOf(t, withDesk())
	ctx := client.Context()
	author := halogentest.CreateAccessToken(t, client, "admin", tests.Staff(t, ctx, models.RoleAuthor), ai.NewAccessToken{})
	editor := halogentest.CreateAccessToken(t, client, "admin", tests.Staff(t, ctx, models.RoleEditor), ai.NewAccessToken{})

	for _, call := range []struct {
		panel, bearer string
		admitted      bool
	}{{"admin", author, true}, {"desk", author, false}, {"desk", editor, true}} {
		if status := callMCP(client, call.panel, call.bearer).Status; status == http.StatusUnauthorized || (status != http.StatusForbidden) != call.admitted {
			t.Errorf("%s answers the call with %d, want it admitted: %t", call.panel, status, call.admitted)
		}
	}
}

func TestACredentialWhoseUserIsGoneAuthenticatesNobody(t *testing.T) {
	client := tests.New(t)
	leaving := tests.Hire(t, client.Context(), models.RoleAuthor, "leaving@forge.example")
	bearer := halogentest.CreateAccessToken(t, client, "admin", leaving, ai.NewAccessToken{})

	if err := model.Delete(client.Context(), leaving); err != nil {
		t.Fatal(err)
	}
	callMCP(client, "admin", bearer).AssertUnauthorized().AssertHeaderContains("WWW-Authenticate", `error="invalid_token"`)
}
