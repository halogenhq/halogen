package tenancy

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A panel on a host of its own, with a fixture panel, the press desk at
// press.example.test/desk, whose titles each answer on a host of theirs
// under {tenant}.example.test: the panel's own pages, its login among them,
// answer on its host, and its links lead there from any host. The
// publisher serves both of its panels from one host, so the reference app
// places no panel domain.

func hostedPressDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Path("/desk").
		Domain("press.example.test").
		Tenant[models.Publication]().
		TenantDomain("{tenant}.example.test").
		Pages(halogen.NewPage[masthead, models.User]("Masthead", policies.ViewPanel).
			Form(func(*masthead) *form.Form { return form.New() }))
}

func TestAPanelOnAHostOfItsOwnAnswersThereAndItsTitlesOnTheirs(t *testing.T) {
	client := tests.New(t, withPanel(hostedPressDesk()))
	guest := client.Client.NewBrowser().WithoutRedirects()

	guest.Get("http://press.example.test/desk/login").AssertOK().AssertProp("panel.path", "/desk")
	guest.Get("/desk/login").AssertNotFound()
	guest.Get("http://forge.example.test/desk/masthead").AssertRedirect("http://press.example.test/desk/login")

	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	editor.Get("http://press.example.test/desk").AssertRedirect("http://forge.example.test/desk")
	page := editor.Get("http://forge.example.test/desk/masthead").AssertOK().AssertProp("panel.tenant.url", "http://forge.example.test/desk")
	guest.Get("http://forge.example.test"+page.Prop[string]("panel.catalogUrl")).AssertOK().
		AssertHeader("Cache-Control", "public, max-age=31536000, immutable")
	if got := client.Route("halogen.press.login"); got != "http://press.example.test/desk/login" {
		t.Errorf("the login's URL is %s", got)
	}
}
