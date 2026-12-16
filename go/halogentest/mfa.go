package halogentest

import (
	"context"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/users"
)

// WithMultiFactorChallengePassed acts as user after a successful challenge.
func WithMultiFactorChallengePassed[U auth.Authenticatable](ctx context.Context, user *U) context.Context {
	return accountflows.WithChallengePassed(auth.WithUser(ctx, user), *user)
}

// AppAuthenticationCode reads the user's current code on the test clock.
func AppAuthenticationCode[U auth.Authenticatable](t testing.TB, ctx context.Context, user *U) string {
	t.Helper()
	settings := accounts.NewMultiFactorAuthentication[U]().App(accounts.NewAppAuthentication())
	factors := accountflows.NewMultiFactor(users.Of[U](), settings.BindMultiFactorAuthentication())
	if err := factors.Check(); err != nil {
		t.Fatal(err)
	}
	if !factors.State(users.Held(user)).App.IsEnabled {
		t.Fatal("the user has no authenticator app")
	}
	code, err := factors.AppCode(ctx, users.Held(user))
	if err != nil {
		t.Fatal(err)
	}
	return code
}

// EmailAuthenticationCode asserts that the panel queued a code for recipient and returns the latest.
func EmailAuthenticationCode(t testing.TB, emails *mailtest.Fake, recipient mail.Recipient) string {
	t.Helper()
	var code string
	for _, item := range emails.Queued[accounts.EmailAuthenticationCode]() {
		if item.HasTo(recipient.MailAddress().Email) {
			code = item.Mailable.Code
		}
	}
	if code == "" {
		t.Fatal("no sign-in code was queued for the user")
	}
	return code
}
