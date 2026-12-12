// Package tests holds the tests of Shop's settings page, which the Go
// edition's page "Build a page from fields, tables and widgets"
// (docs/go/pages/schema-pages.md) shows.
package tests

import (
	"testing"

	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheTeamReadsTheSettingsThatAnAdminChanges(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	settings := map[string]any{
		"store_name":              "Shop & Co",
		"support_email":           "help@example.com",
		"free_shipping_threshold": "50.00",
	}

	read := client.ActingAs(&staff).Get("/admin/settings").AssertOK().AssertInertia("Halogen/Pages/Show")
	page := read.Prop[schema.Page]("page")
	if page.HasSubmit != nil && *page.HasSubmit || page.SubmitDenial == nil || *page.SubmitDenial != "Only an admin changes the store's settings." {
		t.Fatalf("the staff's settings page submits %v, under %v", page.HasSubmit, page.SubmitDenial)
	}
	if name := read.Prop[string]("record.store_name"); name != "Shop" {
		t.Errorf("the page opens on the store name %q, want the default Shop", name)
	}
	client.ActingAs(&staff).PatchJSON("/admin/settings", settings).AssertForbidden()

	client.ActingAs(&admin).WithoutRedirects().PatchJSON("/admin/settings", settings).AssertRedirect("/admin/settings")
	setting, err := models.CurrentSetting(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if setting.StoreName != "Shop & Co" || setting.SupportEmail != "help@example.com" ||
		setting.FreeShippingThreshold == nil || setting.FreeShippingThreshold.Float64() != 50 {
		t.Errorf("the save stored %+v", setting)
	}

	client.ActingAs(&admin).PatchJSON("/admin/settings", map[string]any{
		"store_name": "", "support_email": "help", "free_shipping_threshold": "-1",
	}).AssertUnprocessable()
}
