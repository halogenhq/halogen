package tenancy

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A route prefix before each title's segment, with a fixture panel, the
// press desk at /press, whose titles are under /press/publication: a staff
// member's profile there manages their second factor under its own path.
// The Forge's titles take no prefix, so the reference app places none.

func prefixedDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("press", policies.Admin.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		TenantRoutePrefix("publication").
		Profile(halogen.NewPage[masthead]("Profile", policies.Admin.ViewPanel).
			Form(func(*masthead) *form.Form { return form.New() })).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			App(accounts.NewAppAuthentication().Recoverable()))
}

func TestAProfileUnderATitlesPrefixManagesTheSecondFactor(t *testing.T) {
	client := tests.New(t, withPanel(prefixedDesk()))
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/press/login", map[string]string{"email": author.Email, "password": "password"}).AssertRedirect("/press")

	browser.Get("/press/publication/forge/profile").AssertOK().AssertProp("panel.path", "/press/publication/forge")
	halogentest.ConfirmPassword(browser, "/press", "password").AssertRedirect("/press")
	browser.GetJSON("/press/publication/forge/multi-factor-authentication/app/create").AssertOK()
	browser.GetJSON("/press/forge/multi-factor-authentication/app/create").AssertNotFound()
}
