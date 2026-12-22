package admin

import (
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/models"
	"shop/tests"
)

func TestTheStaffDeleteTheirAccountAndAnAdminKeepsTheirs(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{Panel()}
	}))
	ctx := client.Context()
	admin, err := model.Query[models.User]().WhereEq("email", "admin@example.com").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	staff, err := model.Query[models.User]().WhereEq("email", "staff@example.com").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&admin).Get("/admin/profile").AssertOK().
		AssertProp("accountDeletion.denial", "Ask another admin to close your account.")
	halogentest.WithPasswordConfirmed(client.ActingAs(&admin), &admin).
		Delete("/admin/profile").AssertStatus(http.StatusForbidden)

	client.ActingAs(&staff).Get("/admin/profile").AssertOK().AssertPropMissing("accountDeletion.denial")
	halogentest.WithPasswordConfirmed(client.ActingAs(&staff), &staff).WithoutRedirects().
		Delete("/admin/profile").AssertRedirect("/admin/login")
	if exists, err := model.Query[models.User]().WhereEq("id", staff.ID).Exists(ctx); err != nil || exists {
		t.Fatal("the account stays", err)
	}
}
