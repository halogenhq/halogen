package admin

//#region users-and-access/registration/5
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestAColleagueSignsUpWithAnUnverifiedAddress(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{Panel()}
	}))
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/register", map[string]any{
		"name":                  "Ana Lima",
		"email":                 "ana@example.com",
		"password":              "correct horse battery staple",
		"password_confirmation": "correct horse battery staple",
	}).AssertRedirect("/admin/verify-email")

	ana, err := model.Query[models.User]().WhereEq("email", "ana@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if ana.EmailVerifiedAt != nil {
		t.Fatal("the address counts as verified")
	}
}

//#endregion users-and-access/registration/5
