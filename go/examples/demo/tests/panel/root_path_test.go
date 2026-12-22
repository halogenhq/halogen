package panel

import (
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The Forge's panels answer under a path, and a panel at the root of a host
// of its own has none to put before its pages' own.
func TestAPanelAtTheRootOfItsHostLinksToNoOtherHost(t *testing.T) {
	panels := halogen.For[models.User]()
	const host = "http://desk.example.com"
	renderer := halogentest.NewFixtureRenderer()
	topics := panels.NewResource[models.Tag]().WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Tag, models.User]{ViewAny: policies.ViewAnyTags, Create: policies.CreateTag, Update: policies.UpdateTag, Delete: policies.DeleteTag}).
		Form(func(m *models.Tag) *form.Form { return form.New(form.NewTextInput(&m.Name).Required()) }).
		Table(func(m *models.Tag) *table.Table { return table.New(table.NewTextColumn(&m.Name)) })
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("desk", policies.ViewPanel).
			Path("/").Domain("desk.example.com").
			Renderer(renderer).
			PasswordConfirmation(time.Hour).
			Impersonation().
			SocialLogin(accounts.NewProvider("github")).
			MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().App(accounts.NewAppAuthentication())).
			Profile(halogen.NewPage[desk]("Profile", policies.ViewPanel).
				Form(func(d *desk) *form.Form { return form.New(form.NewTextInput(&d.Name)) })).
			Dashboards(panels.NewDashboard[struct{}]("")).
			Resources(topics))
	}))
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)

	guest := client.NewBrowser().WithoutRedirects()
	linksHere(t, guest.Get(host+"/login").AssertOK())
	guest.Get(host + "/").AssertRedirect(host + "/login")
	guest.PostJSON(host+"/login", map[string]string{"email": admin.Email, "password": "password"}).
		AssertRedirect(host + "/multi-factor-authentication/challenge")
	linksHere(t, guest.Get(host+"/multi-factor-authentication/challenge").AssertOK())

	browser := conformance.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser().WithoutRedirects(), "admin")
	for _, page := range []string{"/", "/tags", "/tags/1/edit", "/profile", "/confirm-password"} {
		linksHere(t, browser.Get(host+page).AssertOK())
	}
	index := browser.Get(host + "/tags").AssertOK()
	if navigation := index.Prop[[]schema.NavigationGroup]("panel.navigation"); len(navigation) == 0 || navigation[0].Items[0].URL != "/tags" {
		t.Errorf("the sidebar links to %+v", navigation)
	}
	// The renderer puts a resource's slug after it.
	index.AssertProp("panel.path", "")

	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	acting := halogentest.ImpersonatedBy(client.ActingAs(author), "/", admin, author)
	if stop := acting.Get(host + "/").AssertOK().Prop[schema.Auth]("auth").Impersonation; stop == nil || stop.StopURL != host+"/impersonation" {
		t.Errorf("the impersonation's banner is %+v", stop)
	}
}

type desk struct {
	Name string `json:"name"`
}

func linksHere(t *testing.T, page *webtest.Response) {
	t.Helper()
	for _, start := range []string{`"//`, `&#34;//`} {
		if _, link, found := strings.Cut(page.Body, start); found {
			t.Errorf("%s links to another host: //%.60s", page.Request.URL, link)
		}
	}
	if policy := page.Header.Get("Content-Security-Policy"); strings.Contains(policy, " //") {
		t.Errorf("%s reports to another host: %s", page.Request.URL, policy)
	}
}
