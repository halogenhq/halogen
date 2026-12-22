package admin

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/factory"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheStaffLogInWithTheCodeOnTheirFob(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{Panel()}
	}))
	httpclienttest.New(client).
		Respond("fobs.example.com/verify", httpclienttest.Status(200)).
		Respond("fobs.example.com/revoke", httpclienttest.Status(200))
	staff := client.Create(factories.User.State(factories.Staff, func(_ *factory.Faker, user *models.User) {
		user.KeyFobSerial = new("KF-1042")
	}))
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{"email": staff.Email, "password": "password"}).
		AssertRedirect("/admin/multi-factor-authentication/challenge")
	browser.PostJSON("/admin/multi-factor-authentication/challenge", map[string]string{"provider": "key-fob", "code": "123456"}).
		AssertRedirectContains("/admin")

	if err := (KeyFobs{}).Disable(client.Context(), &staff); err != nil {
		t.Fatal(err)
	}
	client.Client.NewBrowser().WithoutRedirects().
		PostJSON("/admin/login", map[string]string{"email": staff.Email, "password": "password"}).
		AssertRedirect("/admin")
}
