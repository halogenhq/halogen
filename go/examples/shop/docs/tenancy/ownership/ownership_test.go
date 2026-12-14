// Package ownership runs the resources of the Go edition's page "Assign
// tenant ownership to records" apart from the other samples, since the tables
// it migrates need a test database of its own.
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
	categories "shop/docs/tenancy/ownership/categories"
	coupons "shop/docs/tenancy/ownership/coupons"
	"shop/docs/tenancy/ownership/migrations"
	"shop/docs/tenancy/ownership/models"
	suppliers "shop/docs/tenancy/ownership/suppliers"
	tenants "shop/docs/tenancy/set-up/admin"
	"shop/tests"
)

func TestEachStoreKeepsItsOwnCouponsAndSuppliers(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages = append(o.Packages, tenants.Panel().Resources(coupons.Coupons(), suppliers.Suppliers(), categories.Categories()))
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
