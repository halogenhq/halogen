package tenancy

import (
	"encoding/json/v2"
	"html"
	"regexp"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// Tenant domains, with a fixture panel, the press desk at /press, whose
// titles each answer on a host of their own under {tenant}.example.test: a
// host whose title doesn't exist or that the user doesn't belong to is a
// 404, the panel's own path leads to the default title's host, and the
// panel's own pages stay on APP_URL's host. The publisher keeps its titles
// under one host, so the reference app places no tenant domain.

type masthead struct{}

func pressDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		TenantDomain("{tenant}.example.test").
		Pages(halogen.NewPage[masthead]("Masthead", policies.ViewPanel).
			Form(func(*masthead) *form.Form { return form.New() }))
}

func withPanel(panel *halogen.Panel[models.User]) laraveltest.Option {
	return laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, panel)
	})
}

var versionPattern = regexp.MustCompile(`(?is)<script\s(?:[^>]*\s)?data-page(?:[\s=][^>]*)?>(.*?)</script>`)

func versionOf(t *testing.T, response *webtest.Response) string {
	t.Helper()
	found := versionPattern.FindStringSubmatch(response.Body)
	if found == nil {
		t.Fatal("the response isn't a full visit's page")
	}
	var page struct {
		Version string `json:"version"`
	}
	if err := json.Unmarshal([]byte(html.UnescapeString(found[1])), &page); err != nil {
		t.Fatal(err)
	}

	return page.Version
}

func TestAPanelWithTenantDomainsBoots(t *testing.T) {
	if err := pressDesk().Check(); err != nil {
		t.Fatal(err)
	}
}

func TestATitleAnswersItsMembersOnItsHost(t *testing.T) {
	client := tests.New(t, withPanel(pressDesk()))
	editor := tests.As(t, client, models.RoleEditor)

	editor.Get("http://forge.example.test/press/masthead").AssertOK().
		AssertProp("panel.path", "/press").
		AssertProp("panel.tenant.name", "The Forge").
		AssertProp("panel.tenant.url", "http://forge.example.test/press")
}

func TestAHostOfAnotherTitleOrOfNoneIsNotFound(t *testing.T) {
	client := tests.New(t, withPanel(pressDesk()))
	author := tests.As(t, client, models.RoleAuthor)

	for _, url := range []string{
		"http://anvil.example.test/press",
		"http://anvil.example.test/press/masthead",
		"http://gone.example.test/press/masthead",
	} {
		author.Get(url).AssertNotFound()
	}
}

func TestATitlesPagesAnswerOnItsHostAlone(t *testing.T) {
	client := tests.New(t, withPanel(pressDesk()))
	editor := tests.As(t, client, models.RoleEditor)

	editor.Get("/press/masthead").AssertNotFound()
	editor.Get("/press/forge/masthead").AssertNotFound()
}

func TestThePanelsPathLeadsToTheDefaultTitlesHost(t *testing.T) {
	client := tests.New(t, withPanel(pressDesk()))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	editor.Get("/press").AssertRedirect("http://forge.example.test/press")
	version := versionOf(t, editor.Get("http://forge.example.test/press/masthead").AssertOK())
	editor.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).Get("/press").
		AssertConflict().
		AssertHeader("X-Inertia-Location", "http://forge.example.test/press")
}

func TestAGuestLogsInOnThePanelsOwnHost(t *testing.T) {
	client := tests.New(t, withPanel(pressDesk()))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	version := versionOf(t, editor.Get("http://forge.example.test/press/masthead").AssertOK())
	guest := client.Client.NewBrowser().WithoutRedirects()

	guest.Get("http://forge.example.test/press/masthead").AssertRedirect("http://localhost/press/login")
	guest.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).Get("http://forge.example.test/press/masthead").
		AssertConflict().
		AssertHeader("X-Inertia-Location", "http://localhost/press/login")
	editor.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).PostJSON("http://forge.example.test/press/logout", map[string]any{}).
		AssertConflict().
		AssertHeader("X-Inertia-Location", "http://localhost/press/login")
}

func TestEachHostListsOnlyItsTitlesWriters(t *testing.T) {
	client := tests.New(t, withPanel(rosterDesk().TenantDomain("{tenant}.example.test")))
	ctx := client.Context()
	forge := member(t, ctx, "Mai Tran", "mai.tran@forge.example.test", title(t, ctx, "forge"))
	anvil := member(t, ctx, "Mai Tran", "mai.tran@anvil.example.test", title(t, ctx, "anvil"))
	admin := tests.As(t, client, models.RoleAdmin)
	for host, ids := range map[string][2]int64{"forge": {forge.ID, anvil.ID}, "anvil": {anvil.ID, forge.ID}} {
		list := halogentest.ReadList(t, admin.Get("http://"+host+".example.test/press/roster?search=Mai+Tran").AssertOK())
		list.AssertCountTableRecords(1).AssertCanSeeTableRecords(ids[0]).AssertCanNotSeeTableRecords(ids[1])
	}
}
