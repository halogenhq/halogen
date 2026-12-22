// Package ownership holds the tests for docs/users/tenancy.md.
package ownership

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"
	"shop/database/factories"
	categories "shop/docs/users-and-access/tenancy/ownership/categories"
	coupons "shop/docs/users-and-access/tenancy/ownership/coupons"
	"shop/docs/users-and-access/tenancy/ownership/migrations"
	"shop/docs/users-and-access/tenancy/ownership/models"
	redemptions "shop/docs/users-and-access/tenancy/ownership/redemptions"
	suppliers "shop/docs/users-and-access/tenancy/ownership/suppliers"
	tenants "shop/docs/users-and-access/tenancy/set-up/admin"
	"shop/tests"
)

func TestEachStoreKeepsItsOwnCouponsAndSuppliers(t *testing.T) {
	registered := coupons.Coupons()
	panel := tenants.Panel().Resources(registered, redemptions.Redemptions(), suppliers.Suppliers(), categories.Categories())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages = append(o.Packages, panel)
	}))
	ctx := client.Context()
	audio, books := models.Store{Name: "Audio", Slug: "audio"}, models.Store{Name: "Books", Slug: "books"}
	for _, store := range []*models.Store{&audio, &books} {
		if err := model.Create(ctx, store); err != nil {
			t.Fatal(err)
		}
	}
	admin := client.Create(factories.User)
	browser := client.ActingAs(&admin).Client.WithoutRedirects()
	for _, store := range []string{"audio", "books"} {
		browser.From("/shops/"+store+"/coupons/create").PostJSON("/shops/"+store+"/coupons", map[string]any{"code": "WELCOME10", "percent_off": 10}).AssertFound()
	}
	browser.From("/shops/audio/coupons/create").PostJSON("/shops/audio/coupons", map[string]any{"code": "WELCOME10", "percent_off": 20}).AssertInvalid("code")
	client.AssertDatabaseHas("coupons", db.Values{"store_id": audio.ID, "code": "WELCOME10"})
	client.AssertDatabaseHas("coupons", db.Values{"store_id": books.ID, "code": "WELCOME10"})
	client.ActingAs(&admin).Get("/shops/audio/coupons").AssertOK().AssertProp("records.total", 1.0)

	browser.From("/shops/books/suppliers/create").PostJSON("/shops/books/suppliers", map[string]any{"name": "Paper Mill", "email": "orders@papermill.example"}).AssertFound()
	client.AssertDatabaseHas("store_supplier", db.Values{"store_id": books.ID})
	client.ActingAs(&admin).Get("/shops/audio/suppliers").AssertOK().AssertProp("records.total", 0.0)
	client.ActingAs(&admin).Get("/shops/audio/categories").AssertOK()

	coupon, err := model.Query[models.Coupon]().WhereEq("store_id", audio.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Create(ctx, &models.Redemption{CouponID: coupon.ID, CustomerEmail: "hugo@example.com"}); err != nil {
		t.Fatal(err)
	}
	client.ActingAs(&admin).Get("/shops/audio/redemptions").AssertOK().AssertProp("records.total", 1.0)
	client.ActingAs(&admin).Get("/shops/books/redemptions").AssertOK().AssertProp("records.total", 0.0)

	counts, err := coupons.CouponCounts(ctx, panel, registered)
	if err != nil {
		t.Fatal(err)
	}
	if counts["audio"] != 1 || counts["books"] != 1 {
		t.Errorf("the counts are %v", counts)
	}
}

func TestTheBootRefusesAResourceWithoutOwnershipAndAFieldOverTheKey(t *testing.T) {
	halogentest.AssertPanelBoots(t, tenants.Panel().Resources(coupons.Coupons(), suppliers.Suppliers(), categories.Categories()))
	for _, tc := range []struct {
		panel *halogen.Panel[models.User]
		want  string
	}{
		{tenants.Panel().Resources(shop.Tags()), "doesn't say which tenant owns its records"},
		{tenants.Panel().Resources(coupons.Coupons().Form(func(c *models.Coupon) *form.Form {
			return form.New(form.NewTextInput(&c.Code).Required(), form.NewTextInput(&c.StoreID))
		})), "holds the record's tenant"},
	} {
		err := tc.panel.Check()
		if err == nil || !strings.Contains(err.Error(), tc.want) {
			t.Errorf("the boot error %v doesn't say %q", err, tc.want)
		}
		t.Log(err)
	}
}
