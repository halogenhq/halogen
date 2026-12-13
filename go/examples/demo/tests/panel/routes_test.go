package panel

import (
	"net/url"
	"strings"
	"testing"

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
