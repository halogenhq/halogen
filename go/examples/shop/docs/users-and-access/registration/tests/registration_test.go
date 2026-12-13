// Package tests holds the test of the Go edition's page "Let users sign up"
// (docs/go/users-and-access/registration.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	verification "shop/docs/users-and-access/email-verification/routes"
	team "shop/docs/users-and-access/registration/admin"
	rules "shop/docs/users-and-access/registration/rules"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// start returns Shop with a panel that signs colleagues up and verifies
// their address.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Routes.Web = verification.Web
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel()).
			Renderer(react.New()).
			Registration(rules.RegisterPage()).
			EmailVerification()
	}))
}

//#region users-and-access/registration/5

func TestAColleagueSignsUpWithAnUnverifiedAddress(t *testing.T) {
	client := start(t)
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/register", map[string]any{
		"name":                  "Ana Lima",
		"email":                 "ana@example.com",
		"password":              "correct horse battery staple",
		"password_confirmation": "correct horse battery staple",
		"accepts_rules":         true,
	}).AssertRedirect("/admin/verify-email")

	ana, err := model.Query[models.User]().WhereEq("email", "ana@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if ana.EmailVerifiedAt != nil || ana.Role != models.RoleStaff {
		t.Fatalf("Ana signed up as %+v", ana)
	}
}

//#endregion users-and-access/registration/5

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
