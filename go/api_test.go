package halogen_test

import (
	"context"
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/table"
)

func scripted() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).API(api.New())
}

func TestAnAPITakesACredentialAndKeepsItsOwnPaths(t *testing.T) {
	search := panels.NewResource[post]().Slug("search").Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		API(func(*post) *api.Access { return api.NewReadAccess() })

	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).API(api.New().Search()).Resources(search))
	for _, want := range []string{
		`its API accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))`,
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

type recount struct{}

func (recount) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

func (recount) Authorize(context.Context, *user) error { return nil }

func (recount) Handle(context.Context, *user, struct{}) (*action.Result, error) { return nil, nil }

func TestAPanelsActionRunsOnceAndForAProgramAlone(t *testing.T) {
	own := action.NewPanelAction(recount{})
	onPage := halogen.NewPage[struct{}]("Counts", everyone).HeaderActions(action.NewPageAction(recount{}))
	for name, test := range map[string]struct {
		panel *halogen.Panel[user]
		want  string
	}{
		"opened by nothing": {
			scripted().Actions(own),
			"it adds the action recount, which none of its API, its MCP server and its assistant opens: open it with Action on one of them, or show it in the user menu with navigation.NewActionMenuItem",
		},
		"added twice": {
			scripted().Actions(own, own).API(api.New().Action[recount]()),
			"it adds the action recount twice, or two actions of that name: add each once",
		},
		"never added": {
			scripted().API(api.New().Action[recount]()),
			"its API serves the recount action, which no page of the panel runs and the panel doesn't add: add it to a page's HeaderActions, or to the panel with Actions",
		},
		"never added, for the assistant": {
			scripted().Assistant(assistant.New().Action[recount]()),
			"its assistant opens the recount action, which no page of the panel runs and the panel doesn't add: add it to a page's HeaderActions, or to the panel with Actions",
		},
		"a page's too": {
			scripted().Renderer(halogentest.NewFixtureRenderer()).Pages(onPage).Actions(own).API(api.New().Action[recount]()),
			"its API serves the recount action, which the page counts runs and the panel adds: keep it in one of them",
		},
	} {
		t.Run(name, func(t *testing.T) {
			if message := boot(t, test.panel); !strings.Contains(message, "halogen: the admin panel: "+test.want) {
				t.Errorf("the boot doesn't say %q:\n%s", test.want, message)
			}
		})
	}
}

func TestAPanelsActionThatItsAssistantProposesRunsForIt(t *testing.T) {
	// The panel keeps no conversations, which stops the boot for another reason.
	message := boot(t, scripted().Actions(action.NewPanelAction(recount{})).Assistant(assistant.New().Action[recount]()))
	if strings.Contains(message, "it adds the action recount") {
		t.Errorf("the boot refuses the action that the assistant opens:\n%s", message)
	}
}

func TestAPanelsActionThatRelatesToAModelWithoutAResourceStopsTheBoot(t *testing.T) {
	message := boot(t, scripted().Actions(action.NewPanelAction(pickAuthor{})).API(api.New().Action[pickAuthor]()))
	want := "halogen: the admin panel's own actions: the pick-author action's author_id field relates to halogen_test.user, which the panel has no resource of: take it out, run `laravel make:halogen-resource user` and put it back beside that resource, whose query scope and policy bound the records it offers"
	if !strings.Contains(message, want) {
		t.Errorf("the boot doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelWithoutUIAnswersItsAPIAloneAndNeverALoginPage(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{scripted().WithoutUI()}})

	for _, path := range []string{"/admin", "/admin/login", "/admin/profile"} {
		client.Client.NewBrowser().Get(path).AssertNotFound()
	}
	halogentest.AssertProblemStatus(t, client.Client.NewBrowser().Get("/admin/api/openapi.json"), http.StatusUnauthorized)
}

func TestANetworkMakesAsManyCallsAsThePanelGivesAUser(t *testing.T) {
	for name, test := range map[string]struct {
		limit rate.Limit
		want  string
	}{
		"a user makes fewer":  {rate.PerMinute(120), "600"},
		"a user makes more":   {rate.PerMinute(1_000), "1000"},
		"more in each second": {rate.PerSecond(20), "1200"},
		"fewer in each hour":  {rate.PerHour(1_000), "600"},
	} {
		t.Run(name, func(t *testing.T) {
			panel := scripted().WithoutUI().API(api.New().RateLimit(test.limit)).MCP(mcp.New().RateLimit(test.limit))
			client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
			client.Client.NewBrowser().Get("/admin/api/posts").AssertUnauthorized().AssertHeader("X-RateLimit-Limit", test.want)
			client.Client.NewBrowser().PostJSON("/admin/mcp", listTools).AssertUnauthorized().AssertHeader("X-RateLimit-Limit", test.want)
		})
	}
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
