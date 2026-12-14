package admin

import (
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/tests"
)

func TestStaffCanUseTheEmailedLinkOnce(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), Panel()}
	}))
	mail := mailtest.New(client)
	events := eventtest.New(client)
	const login = "staff@example.com"
	guest := client.Client.NewBrowser()
	const request = "/admin/forgot-password"
	for _, address := range []string{"unknown@example.com", login} {
		response := guest.From(request).PostJSON(request, map[string]any{"email": address}).AssertOK()
		halogentest.AssertNotified(t, response, schema.StatusSuccess, "If an account matches, we've emailed it a link to reset its password.")
	}
	halogentest.AssertSecurityEvent(t, events, func(e halogen.PasswordResetRequested) bool {
		return e.Panel == "/admin" && e.Login == login
	})
	queued := mail.Queued[auth.ResetPasswordEmail]()
	if len(queued) != 1 || !queued[0].HasTo(login) {
		t.Fatalf("expected one password reset email to %s", login)
	}
	link, err := url.Parse(queued[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}
	guest.Get("/admin/reset-password/invalid?"+link.RawQuery).AssertOK().AssertProp("isExpired", true)
	page := guest.Get(link.RequestURI()).AssertOK()
	page.AssertProp("isExpired", false).AssertProp("login", login)
	const password = "replacement-password"
	guest.WithoutRedirects().PostJSON("/admin/reset-password", map[string]any{
		"email": login, "token": page.Prop[string]("token"),
		"password": password, "password_confirmation": password,
	}).AssertRedirect("/admin/login")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.PasswordReset) bool {
		return e.Panel == "/admin" && e.Actor != ""
	})
	guest.Get(link.RequestURI()).AssertOK().AssertProp("isExpired", true)
	guest.WithoutRedirects().PostJSON("/admin/login", map[string]any{"email": login, "password": password}).AssertRedirect("/admin")
}
