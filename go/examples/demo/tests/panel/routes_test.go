package panel

import (
	"net/url"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestTheMagazinesHomePageKeepsOutOfThePanels(t *testing.T) {
	home := tests.New(t).Get("/").AssertOK()
	for _, want := range []string{`<a href="/login">`, `<a href="/admin/login">`} {
		if !strings.Contains(home.Body, want) {
			t.Errorf("the home page doesn't hold %s:\n%s", want, home.Body)
		}
	}
	if strings.Contains(home.Body, "/vendor/halogen-react/") || strings.Contains(home.Body, "data-page") {
		t.Errorf("the home page draws a panel:\n%s", home.Body)
	}
}

func TestAWriterWhoAskedForNoPageLogsInToTheHomePageAndStaysThere(t *testing.T) {
	writer := tests.New(t).Client.NewBrowser().WithoutRedirects()
	writer.From("/login").Post("/login", url.Values{"email": {"contributor@example.com"}, "password": {"password"}}).
		AssertRedirect("/")
	writer.Get("/login").AssertRedirect("/")
}

func TestBrowsersRevalidateThePanelsPagesAndKeepNoCopyOfAMembers(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	client.Client.NewBrowser().Get("/admin/login").AssertOK().AssertHeader("Cache-Control", "private, no-cache")
	actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge").AssertOK().AssertHeader("Cache-Control", "private, no-store")
	actAs(client.Client.NewBrowser(), "author").Get("/write/forge/drafts").AssertOK().AssertHeader("Cache-Control", "private, no-store")
	client.Client.NewBrowser().Get("/write/register").AssertOK().AssertHeader("Cache-Control", "private, no-cache")
}
