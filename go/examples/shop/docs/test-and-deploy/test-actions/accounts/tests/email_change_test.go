package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	profile "shop/docs/users-and-access/profile/email-change/admin"
	"shop/tests"
)

//#region testing/actions-and-accounts/email-change

// withEmailChange serves a panel whose profile confirms a changed address. A
// test of your own panel calls tests.New(t) alone.
func withEmailChange(_ testing.TB, options *laravel.Options) {
	options.Packages = []laravel.Package{profile.Panel()}
}

func TestTheOldAddressTakesTheChangeBack(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withEmailChange))
	emails, events := mailtest.New(client), eventtest.New(client)
	const old, next = "admin@example.com", "olivia@shop.test"
	const page = "/admin/profile"
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{"email": old, "password": "password"}).
		AssertRedirect("/admin")
	browser.From(page).PatchJSON(page, map[string]string{
		"name": "Olivia Martin", "email": next, "current_password": "password",
	}).AssertRedirect(page)
	browser.Get(page).AssertOK().AssertProp("record.email", old)

	verify, revert := halogentest.EmailChangeLinks(t, emails, old, next)
	browser.Get(verify).AssertRedirect("/admin")
	browser.Get(page).AssertOK().AssertProp("record.email", next)

	client.Client.NewBrowser().WithoutRedirects().Get(revert).AssertRedirect("/admin/login")
	browser.Get(page).AssertOK().AssertProp("record.email", old)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.EmailChangeReverted) bool {
		return e.Actor == "1"
	})
}

//#endregion testing/actions-and-accounts/email-change
