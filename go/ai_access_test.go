package halogen_test

import (
	"context"
	"net/http"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/table"
)

func servedPanel(server halogen.MCPServer) *halogen.Panel[member] {
	return halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).
		MCP(server)
}

var listTools = map[string]any{"jsonrpc": "2.0", "id": 1, "method": "tools/list"}

const askForCredential = `Bearer resource_metadata="http://example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"`

func TestTheMCPServerTakesACredentialWithEachPostAndNeverTheSession(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{servedPanel(mcp.New())}})

	client.Client.NewBrowser().Get("/admin/mcp").AssertStatus(http.StatusMethodNotAllowed).AssertHeader("Allow", "POST")
	client.Client.NewBrowser().Delete("/admin/mcp").AssertStatus(http.StatusMethodNotAllowed).AssertHeader("Allow", "POST")
	client.Client.NewBrowser().PostJSON("/admin/mcp", listTools).AssertUnauthorized().AssertHeader("WWW-Authenticate", askForCredential)
	client.ActingAs(&member{ID: 1}).PostJSON("/admin/mcp", listTools).AssertUnauthorized().AssertHeader("WWW-Authenticate", askForCredential)
	// The checksum of a token is checked before the database is asked.
	client.Client.NewBrowser().WithToken("halogen_"+strings.Repeat("A", 74)).PostJSON("/admin/mcp", listTools).AssertUnauthorized().
		AssertHeader("WWW-Authenticate", askForCredential+`, error="invalid_token"`)
}

func TestTheMCPServerRefusesAPageOfAnotherSiteBeforeItsCredential(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{servedPanel(mcp.New().AllowedOrigins("https://chat.example.net"))}})

	for origin, status := range map[string]int{
		"https://evil.test":        http.StatusForbidden,
		"null":                     http.StatusForbidden,
		"http://example.com.evil":  http.StatusForbidden,
		"https://example.com":      http.StatusForbidden,
		"http://example.com":       http.StatusUnauthorized,
		"https://chat.example.net": http.StatusUnauthorized,
	} {
		client.Client.NewBrowser().WithHeader("Origin", origin).PostJSON("/admin/mcp", listTools).AssertStatus(status)
	}
}

func TestTheProtectedResourceNamesTheAuthorizationServerThatThePanelHas(t *testing.T) {
	const protected, authorization = "/.well-known/oauth-protected-resource/admin/mcp", "/.well-known/oauth-authorization-server/admin"
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{servedPanel(mcp.New())}})
	client.GetJSON(protected).AssertOK().AssertHeader("Cache-Control", "public, max-age=3600").
		AssertJSONPath("resource", "http://example.com/admin/mcp").AssertJSONPath("authorization_servers", []any{})
	client.GetJSON(authorization).AssertNotFound()

	client = laraveltest.New(t, laravel.Options{Packages: []laravel.Package{servedPanel(mcp.New()).OAuth(ai.NewOAuthServer("halogen_oauth"))}})
	client.GetJSON(protected).AssertOK().AssertJSONPath("authorization_servers", []any{"http://example.com/admin"})
	client.GetJSON(authorization).AssertOK().AssertJSONPath("issuer", "http://example.com/admin").
		AssertJSONPath("token_endpoint", "http://example.com/admin/oauth/token").
		AssertJSONPath("code_challenge_methods_supported", []any{"S256"})
	client.PostJSON("/admin/oauth/register", map[string]any{"redirect_uris": []string{"https://client.example.com/callback"}}).AssertNotFound()
}

func TestAPanelServesMCPOnlyWithACredentialAndOAuthOnlyWithAServer(t *testing.T) {
	for name, test := range map[string]struct {
		panel *halogen.Panel[user]
		want  string
	}{
		"no credential": {halogen.NewPanel("admin", everyone).MCP(mcp.New()), "its MCP server accepts no credential: keep personal access tokens with AccessTokens("},
		"no server":     {halogen.NewPanel("admin", everyone).OAuth(ai.NewOAuthServer("halogen_oauth")), "its OAuth server issues tokens for an MCP server or an HTTP API, which the panel has neither of: add MCP(mcp.New()) or API(api.New()), or drop OAuth"},
		"no calls":      {scripted().API(api.New().RateLimit(0)), "its API takes 0 calls a minute from a user: let it take 1 or more"},
		"no writes":     {scripted().MCP(mcp.New().WriteRateLimit(0)), "its MCP server takes 0 writes a minute from a user: let it take 1 or more"},
	} {
		t.Run(name, func(t *testing.T) {
			if message := boot(t, test.panel.Renderer(halogentest.NewFixtureRenderer())); !strings.Contains(message, "halogen: the admin panel: "+test.want) {
				t.Errorf("the boot doesn't say %q:\n%s", test.want, message)
			}
		})
	}
}

func TestAnAPIAloneTakesTheTokensOfTheAuthorizationServer(t *testing.T) {
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		OAuth(ai.NewOAuthServer("halogen_oauth")).
		API(api.New())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.GetJSON("/.well-known/oauth-authorization-server/admin").AssertOK().
		AssertJSONPath("issuer", "http://example.com/admin").
		AssertJSONPath("grant_types_supported", []any{"authorization_code", "refresh_token"})
	client.GetJSON("/.well-known/oauth-protected-resource/admin/api").AssertOK().
		AssertJSONPath("resource", "http://example.com/admin/api").
		AssertJSONPath("authorization_servers", []any{"http://example.com/admin"})
	client.GetJSON("/.well-known/oauth-protected-resource/admin/mcp").AssertNotFound()
}

func TestAnAccessOpensOnlyWhatTheResourceRuns(t *testing.T) {
	posts := panels.NewResource[post]().Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RecordActions(action.NewReplicateAction()).
		EditHeaderActions().
		AI(func(p *post) *ai.Access {
			return ai.NewReadAccess().Delete().Action[archive]().Action[action.ReplicateAction]().BulkAction[archive]()
		})

	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).MCP(mcp.New()).Resources(posts))
	for _, want := range []string{
		"its AI access opens deleting a record, which the resource doesn't run: show action.NewDeleteAction",
		"its AI access opens the archive action, which the resource doesn't run",
		"its AI access opens the replicate action, which only the panel's pages run: open creating a record",
		"its AI access opens the archive bulk action, which the resource doesn't run: show it in its ToolbarActions",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAnActionsToolTakesAnInputThatTurnsIntoItsModals(t *testing.T) {
	entries := panels.NewResource[entry]().Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		RecordActions(action.NewRecordAction(archive{})).
		AI(func(*entry) *ai.Access {
			return ai.NewReadAccess().ActionWith[archive](ai.NewActionTool().Input(func(day string) time.Time { return time.Time{} }))
		})
	posts := panels.NewResource[post]().Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		AI(func(*post) *ai.Access { return ai.NewReadAccess().ActionWith[archive](nil) })

	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).MCP(mcp.New()).Resources(entries, posts))
	for _, want := range []string{
		"its AI access gives the archive action a tool whose Input turns string into time.Time, where the action's modal takes struct {}: return the modal's input from the function",
		"its ActionWith of archive takes no tool: pass ai.NewActionTool()",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot doesn't say %q:\n%s", want, message)
		}
	}
}

// A token names its user by the key alone, so one of a reader would act as the staff member with the same key.
func TestTwoPanelsOfTwoUserTypesKeepTheirTokensApart(t *testing.T) {
	readers := halogen.NewPanel("readers", everyone).Renderer(halogentest.NewFixtureRenderer()).MCP(mcp.New())
	if _, err := laravel.New(laravel.Options{Packages: []laravel.Package{
		servedPanel(mcp.New()), readers.AccessTokens(ai.NewAccessTokens("halogen_access_tokens")),
	}}); err == nil || !strings.Contains(err.Error(), "where a token of one would act as a user of the other: give each its own table") {
		t.Errorf("the application starts with %v", err)
	}
	if _, err := laravel.New(laravel.Options{Packages: []laravel.Package{
		servedPanel(mcp.New()), readers.AccessTokens(ai.NewAccessTokens("reader_access_tokens")),
	}}); err != nil {
		t.Errorf("two tables don't boot: %v", err)
	}
}
