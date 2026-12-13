package halogentest

import (
	"net/url"
	"testing"

	laravel "go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/schema"
)

// WithPasswordConfirmed starts a session in which user confirmed their
// password at the test clock's now, so that a page or an action behind the
// panel's PasswordConfirmation lets them through until it times out. The
// session is a new one, for a client that acts as user with ActingAs:
//
//	halogentest.WithPasswordConfirmed(client.ActingAs(&admin), &admin).PostJSON(change, input)
func WithPasswordConfirmed(client *laraveltest.Client, user laravel.Authenticatable) *laraveltest.Client {
	return client.WithSession(map[string]any{
		accountsession.ConfirmedKey: accountsession.Confirmed{User: user.AuthIdentifier(), At: client.Now()},
	})
}

// ImpersonatedBy starts a session in which impersonator acts as user, from
// the panel at panel, such as /admin, as the panel's Impersonation starts
// one, so that its pages show the banner that stops it. The session is a new
// one, for a client that acts as user with ActingAs.
func ImpersonatedBy(client *laraveltest.Client, panel string, impersonator, user laravel.Authenticatable) *laraveltest.Client {
	return client.WithSession(map[string]any{
		accountsession.ImpersonatorKey: accountsession.Impersonation{Panel: panel, Actor: impersonator.AuthIdentifier(), Target: user.AuthIdentifier()},
	})
}

// AccountEvent is an account event that AssertSecurityEvent checks with Laravel's fake.
type AccountEvent interface {
	auth.Registered | auth.EmailChangeRequested | auth.EmailChanged | auth.EmailChangeReverted |
		auth.PasswordConfirmed | auth.PasswordConfirmationFailed | auth.ImpersonationStarted | auth.ImpersonationStopped
}

// VerificationLink returns the latest verification link queued for email.
func VerificationLink(t testing.TB, emails *mailtest.Fake, email string) string {
	t.Helper()
	var link string
	for _, item := range emails.Queued[laravel.VerificationEmail]() {
		if item.HasTo(email) {
			link = item.Mailable.URL
		}
	}
	return signedPath(t, link)
}

// EmailChangeLinks checks both recipients and returns the verification and revert links.
func EmailChangeLinks(t testing.TB, emails *mailtest.Fake, old, email string) (string, string) {
	t.Helper()
	var verify, revert string
	for _, item := range emails.Queued[auth.EmailChangeLink]() {
		if item.HasTo(email) && item.Mailable.Email == email {
			verify = item.Mailable.URL
		}
	}
	for _, item := range emails.Queued[auth.EmailChangeNotice]() {
		if item.HasTo(old) && item.Mailable.Email == email {
			revert = item.Mailable.URL
		}
	}
	return signedPath(t, verify), signedPath(t, revert)
}

// ImpersonationURL returns the signed handoff from a staff action.
func ImpersonationURL(t testing.TB, response *webtest.Response) string {
	t.Helper()
	response.AssertStatus(409)
	return signedPath(t, response.Header.Get("X-Inertia-Location"))
}

func signedPath(t testing.TB, link string) string {
	t.Helper()
	parsed, err := url.Parse(link)
	if err != nil || parsed.Query().Get("signature") == "" {
		t.Fatal("expected a signed link")
	}
	return parsed.RequestURI()
}

// AssertImpersonating checks the current user's identity and the stop link on the page.
func AssertImpersonating(t testing.TB, page *webtest.Response, name, stop string) {
	t.Helper()
	shared := page.Prop[schema.Auth]("auth")
	if shared.User == nil || shared.User.Name != name || shared.Impersonation == nil || shared.Impersonation.StopURL != stop {
		t.Fatalf("expected an impersonation of %s with stop link %s, got %+v", name, stop, shared)
	}
}

// AssertNotImpersonating checks that a page omits a stop link.
func AssertNotImpersonating(t testing.TB, page *webtest.Response) {
	t.Helper()
	if page.Prop[schema.Auth]("auth").Impersonation != nil {
		t.Fatal("unexpected impersonation banner")
	}
}

// ConfirmPassword submits a password to the panel's identity check.
func ConfirmPassword(browser *webtest.Client, panel, password string) *webtest.Response {
	return browser.WithoutRedirects().PostJSON(panel+"/confirm-password", map[string]string{"password": password})
}
