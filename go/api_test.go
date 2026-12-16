package halogen_test

import (
	"context"
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func scripted() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).API(api.New())
}

func TestAnAPITakesPersonalAccessTokensAndKeepsItsOwnPaths(t *testing.T) {
	search := panels.NewResource[post]().Slug("search").Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		API(func(*post) *api.Access { return api.NewReadAccess() })

	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).API(api.New().Search()).Resources(search))
	for _, want := range []string{
		`its API takes personal access tokens, which the panel keeps none of: add AccessTokens(ai.NewAccessTokens("halogen_access_tokens"))`,
		"the search resource opens to the API, whose own /search path would shadow it: give it another Slug",
	} {
		if !strings.Contains(message, "halogen: the admin panel: "+want) {
			t.Errorf("the boot doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelWithoutUIServesAProgramAndNothingThatABrowserOpens(t *testing.T) {
	for name, test := range map[string]struct {
		panel *halogen.Panel[user]
		want  string
	}{
		"a renderer": {scripted().Renderer(halogentest.NewFixtureRenderer()), "it has no UI, so no renderer draws it: drop Renderer, or drop WithoutUI"},
		"no program": {halogen.NewPanel("admin", everyone), "it has no UI and serves neither an API nor an MCP server: add API(api.New()) or MCP(mcp.New()), or drop WithoutUI"},
		"a reset":    {scripted().PasswordReset(), "it has no UI, but has a password reset, which only a browser opens: drop it, or drop WithoutUI"},
		"a search":   {halogen.NewPanel("admin", everyone).AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).API(api.New().Search()), "its API searches the records with the global search, whose results lead to pages that a panel without UI has none of: drop Search"},
	} {
		t.Run(name, func(t *testing.T) {
			if message := boot(t, test.panel.WithoutUI()); !strings.Contains(message, "halogen: the admin panel: "+test.want) {
				t.Errorf("the boot doesn't say %q:\n%s", test.want, message)
			}
		})
	}
}

func TestAPanelWithoutUIAnswersItsAPIAloneAndNeverALoginPage(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{scripted().WithoutUI()}})

	for _, path := range []string{"/admin", "/admin/login", "/admin/profile"} {
		client.Client.NewBrowser().Get(path).AssertNotFound()
	}
	halogentest.AssertProblemStatus(t, client.Client.NewBrowser().Get("/admin/api/openapi.json"), http.StatusUnauthorized)
}

func TestAnAPIServesBesideTheImpersonationLink(t *testing.T) {
	members := func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", members).Renderer(halogentest.NewFixtureRenderer()).Impersonation().
			AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).API(api.New()),
	}})

	for _, path := range []string{"/admin/api", "/admin/api/openapi.json"} {
		halogentest.AssertProblemStatus(t, client.Client.NewBrowser().Get(path), http.StatusUnauthorized)
	}
}
