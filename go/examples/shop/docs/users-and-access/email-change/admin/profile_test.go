package admin

//#region users-and-access/email-change/4
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/tests"
)

func profileClient(t *testing.T) *laraveltest.Client {
	t.Helper()
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), Panel()}
	}))
}

func TestVerifyAndRevertEmail(t *testing.T) {
	client := profileClient(t)
	emails := mailtest.New(client)
	events := eventtest.New(client)
	const old, next = "admin@example.com", "olivia@shop.test"
	const page = "/admin/profile"
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": old, "password": "password",
	}).AssertRedirect("/admin")
	browser.From(page).PatchJSON(page, map[string]string{
		"name": "Olivia Martin", "email": next, "current_password": "password",
	}).AssertRedirect(page)

	verify, revert := halogentest.EmailChangeLinks(t, emails, old, next)
	browser.Get(page).AssertOK().AssertProp("record.email", old)
	browser.Get(verify).AssertRedirect("/admin")
	browser.Get(page).AssertOK().AssertProp("record.email", next)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.EmailChanged) bool {
		return e.Actor == "1"
	})

	client.Client.NewBrowser().WithoutRedirects().Get(revert).AssertRedirect("/admin/login")
	browser.Get(page).AssertOK().AssertProp("record.email", old)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.EmailChangeReverted) bool {
		return e.Actor == "1"
	})
}

//#endregion users-and-access/email-change/4
