// Package pages runs the panels of the Go edition's page "Switch, register
// and manage tenants".
package pages

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/tenancy/tenant-pages/admin"
	menu "shop/docs/tenancy/tenant-pages/menu"
	"shop/models"
	"shop/tests"
)

func TestAnAdminOpensAStoreAndRenamesIt(t *testing.T) {
	halogentest.AssertPanelBoots(t, menu.Panel())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages = append(o.Packages, admin.Panel())
	}))
	owner := client.Create(factories.User)
	browser := client.ActingAs(&owner).Client.WithoutRedirects()
	browser.Get("/shops").AssertRedirect("/shops/new")
	browser.From("/shops/new").PatchJSON("/shops/new", map[string]any{"name": "Audio", "slug": "new"}).AssertInvalid("slug")
	browser.From("/shops/new").PatchJSON("/shops/new", map[string]any{"name": "Audio", "slug": "audio"}).AssertRedirect("http://example.com/shops/audio")
	browser.From("/shops/audio/store").PatchJSON("/shops/audio/store", map[string]any{"name": "Audio & Hi-Fi"}).AssertRedirect("/shops/audio/store")
	store, err := model.Query[models.Store]().WhereEq("slug", "audio").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if store.Name != "Audio & Hi-Fi" {
		t.Errorf("the store is %+v", store)
	}
	client.AssertDatabaseHas("store_user", db.Values{"store_id": store.ID, "user_id": owner.ID})
}
