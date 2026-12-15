package admin

//#region users-and-access/impersonation/4
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/tests"
)

func TestAdminReturnsFromStaffAccount(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), Panel()}
	}))
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": "admin@example.com", "password": "password",
	}).AssertRedirect("/admin")

	browser.PostJSON("/admin/team/1/actions/impersonate", map[string]any{}).AssertForbidden()
	run := browser.WithHeader("X-Inertia", "true").
		PostJSON("/admin/team/2/actions/impersonate", map[string]any{})
	browser.Get(halogentest.ImpersonationURL(t, run)).AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e accounts.ImpersonationStarted) bool {
		return e.Actor == "1" && e.Impersonated == "2"
	})
	halogentest.AssertImpersonating(t, browser.Get("/admin").AssertOK(),
		"Sam Rivera", "http://example.com/admin/impersonation")
	browser.Get("/admin/team").AssertForbidden()

	browser.Delete("/admin/impersonation").AssertRedirect("/admin")
	restored := browser.Get("/admin/team").AssertOK().AssertProp("auth.user.name", "Olivia Martin")
	halogentest.AssertNotImpersonating(t, restored)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.ImpersonationStopped) bool {
		return e.Actor == "1" && e.Impersonated == "2"
	})
}

//#endregion users-and-access/impersonation/4
