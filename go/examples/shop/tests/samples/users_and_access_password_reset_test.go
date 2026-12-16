package samples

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

	passwordreset "shop/docs/users-and-access/password-reset/admin"
	"shop/tests"
)

// The Forge's tests and the case authentication/password-reset-throttle
// check the link, the reset and the answer to an unknown address.
func TestAResetIsRequestedAndDoneWithItsSecurityEvents(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), passwordreset.Panel()}
	}))
	mail := mailtest.New(client)
	events := eventtest.New(client)
	const email = "staff@example.com"
	guest := client.Client.NewBrowser()
	const request = "/admin/forgot-password"
	guest.From(request).PostJSON(request, map[string]any{"email": email}).AssertOK()
	halogentest.AssertSecurityEvent(t, events, func(e halogen.PasswordResetRequested) bool {
		return e.Panel == "/admin" && e.Email == email
	})
	queued := mail.Queued[auth.ResetPasswordEmail]()
	if len(queued) != 1 {
		t.Fatalf("%d password reset emails are queued", len(queued))
	}
	link, err := url.Parse(queued[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}
	guest.Get("/admin/reset-password/invalid?"+link.RawQuery).AssertOK().AssertProp("isExpired", true)
	page := guest.Get(link.RequestURI()).AssertOK()
	const password = "replacement-password"
	guest.WithoutRedirects().PostJSON("/admin/reset-password", map[string]any{
		"email": email, "token": page.Prop[string]("token"),
		"password": password, "password_confirmation": password,
	}).AssertRedirect("/admin/login")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.PasswordReset) bool {
		return e.Panel == "/admin" && e.Actor != ""
	})
}
