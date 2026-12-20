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

// The newsroom's server runs calls under a title, and the desk's, which has none, at its own URL.
func callMCP(t *testing.T, client *laraveltest.Client, panel, endpoint, bearer string) *halogentest.MCPResponse {
	t.Helper()

	return halogentest.NewMCP(t, client, panel, endpoint, nil).Token(bearer).Call("tools/list", nil)
}

func TestACredentialOpensNoPanelThatDeniesItsUser(t *testing.T) {
	client := tests.NewOf(t, withDesk())
	ctx := client.Context()
	author := halogentest.CreateAccessToken(t, client, "admin", tests.Staff(t, ctx, models.RoleAuthor), ai.TokenOptions{})
	editor := halogentest.CreateAccessToken(t, client, "admin", tests.Staff(t, ctx, models.RoleEditor), ai.TokenOptions{})

	for _, call := range []struct {
		panel, endpoint, bearer string
		admitted                bool
	}{{"admin", "/admin/forge/mcp", author, true}, {"desk", "/desk/mcp", author, false}, {"desk", "/desk/mcp", editor, true}} {
		want := http.StatusForbidden
		if call.admitted {
			want = http.StatusOK
		}
		callMCP(t, client, call.panel, call.endpoint, call.bearer).AssertStatus(want)
	}
}

func TestACredentialWhoseUserIsGoneAuthenticatesNobody(t *testing.T) {
	client := tests.New(t)
	leaving := tests.Hire(t, client.Context(), models.RoleAuthor, "leaving@forge.example")
	bearer := halogentest.CreateAccessToken(t, client, "admin", leaving, ai.TokenOptions{})

	if err := model.Delete(client.Context(), leaving); err != nil {
		t.Fatal(err)
	}
	callMCP(t, client, "admin", "/admin/forge/mcp", bearer).AssertUnauthorized().AssertHeaderContains("WWW-Authenticate", `error="invalid_token"`)
}
