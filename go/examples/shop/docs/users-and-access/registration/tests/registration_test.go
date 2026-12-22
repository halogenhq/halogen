// Package tests holds the tests for docs/users/registration.md.
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	team "shop/docs/users-and-access/registration/admin"
	verification "shop/docs/users-and-access/registration/email-verification/routes"
	rules "shop/docs/users-and-access/registration/rules"
	"shop/policies"
	"shop/tests"
)

// start returns Shop with a panel that signs colleagues up and verifies
// their address.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Routes.Web = verification.Web
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel).
			Renderer(react.New()).
			Registration(rules.RegisterPage()).
			EmailVerification()
	}))
}

func TestASignUpNamesEveryFieldToFix(t *testing.T) {
	start(t).Client.NewBrowser().PostJSON("/admin/register", map[string]any{"email": "ana@shop.test"}).
		AssertInvalid("name", "email", "password", "accepts_rules")
}

func TestTheSignUpKeepsToWorkAddressesInLowerCase(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Routes.Web = verification.Web
		o.Packages[len(o.Packages)-1] = team.Panel()
	}))
	signUp := func(email string) map[string]any {
		return map[string]any{"name": "Ana Lima", "email": email, "password": "correct horse battery staple", "password_confirmation": "correct horse battery staple"}
	}
	client.Client.NewBrowser().PostJSON("/admin/register", signUp("ana@shop.test")).AssertInvalidMessage("email", "Sign up with your work address.")
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/register", signUp("Ana@Example.com")).AssertRedirect("/admin/verify-email")
	client.AssertDatabaseHas("users", map[string]any{"email": "ana@example.com"})
	client.Client.NewBrowser().PostJSON("/admin/register", signUp("ANA@example.com")).AssertInvalid("email")
}

func TestTheRulesKeepToWorkAddressesInLowerCase(t *testing.T) {
	client := start(t)
	signUp := func(email string) map[string]any {
		return map[string]any{"name": "Ana Lima", "email": email, "password": "correct horse battery staple", "password_confirmation": "correct horse battery staple", "accepts_rules": true}
	}
	client.Client.NewBrowser().PostJSON("/admin/register", signUp("ana@shop.test")).AssertInvalid("email")
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/register", signUp("Ana@Example.com")).AssertRedirect("/admin/verify-email")
	client.AssertDatabaseHas("users", map[string]any{"email": "ana@example.com"})
}
