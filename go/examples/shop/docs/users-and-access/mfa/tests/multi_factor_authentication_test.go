// Package tests holds the tests of the Go edition's page "Configure
// multi-factor authentication" (docs/go/users-and-access/mfa.md).
package tests

//#region users-and-access/mfa/6
import (
	"context"
	"testing"

	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnEmailedCodeLogsTheAdminIn(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	olivia := client.Create(factories.User, func(user *models.User) { user.HasEmailAuthentication = true })
	const challenge = "/admin/multi-factor-authentication/challenge"

	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": olivia.Email, "password": "password",
	}).AssertRedirect(challenge)
	// The challenge mails the code as it opens.
	browser.Get(challenge).AssertOK()
	browser.PostJSON(challenge, map[string]string{
		"provider": "email", "code": halogentest.EmailAuthenticationCode(t, emails, &olivia),
	}).AssertRedirect("/admin")
	browser.Get("/admin/orders").AssertOK()

	// Requests sent as a user skip the login, so they say the challenge passed.
	client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &olivia)
	}).Get("/admin/orders").AssertOK()
}

//#endregion users-and-access/mfa/6
