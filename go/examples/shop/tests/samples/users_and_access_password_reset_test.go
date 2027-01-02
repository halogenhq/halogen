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

	passwordreset "shop/docs/users-and-access/password-reset/admin"
	passwordcommands "shop/docs/users-and-access/password-reset/commands"
	"shop/tests"
)

// The Forge's tests and the case authentication/password-reset-throttle
// check the link, the reset and the answer to an unknown address.
func TestAResetIsRequestedAndDoneWithItsSecurityEvents(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{passwordreset.Panel()}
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

func TestAPasswordIsSetFromTheServer(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Commands = append(options.Commands, &passwordcommands.SetPassword{})
	}))
	const password = "replacement-password"
	client.Command("user:password staff@example.com", laraveltest.Answer("New password", password)).AssertSuccessful()
	client.Client.NewBrowser().WithoutRedirects().
		PostJSON("/admin/login", map[string]any{"email": "staff@example.com", "password": password}).
		AssertRedirect("/admin")
}
