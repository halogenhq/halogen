package admin

//#region users-and-access/profile/password-confirmation-3
import (
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestConfirmPassword(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	user := client.Create(factories.User)
	browser := client.ActingAs(&user).Client
	halogentest.ConfirmPassword(browser, "/admin", "wrong").AssertUnprocessable().AssertInvalid("password")
	halogentest.AssertSecurityEvent(t, events, func(e accounts.PasswordConfirmationFailed) bool {
		return e.Actor == user.AuthIdentifier()
	})
	halogentest.ConfirmPassword(browser, "/admin", "password").AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e accounts.PasswordConfirmed) bool {
		return e.Actor == user.AuthIdentifier()
	})
}

//#endregion users-and-access/profile/password-confirmation-3
