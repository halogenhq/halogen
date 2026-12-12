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

	const settingsURL = "/admin/store/settings"
	client.ActingAs(&staff).WithoutRedirects().Get("/admin/store").AssertRedirect(settingsURL)
	read := client.ActingAs(&staff).Get(settingsURL).AssertOK().AssertInertia("Halogen/Pages/Show")
	read.AssertProp("subNavigation.0.url", settingsURL).AssertProp("subNavigation.0.isActive", true)
	read.AssertProp("breadcrumbs.0.title", "Store")
	page := read.Prop[schema.Page]("page")
	if page.HasSubmit != nil && *page.HasSubmit || page.SubmitDenial == nil || *page.SubmitDenial != "Only an admin changes the store's settings." {
		t.Fatalf("the staff's settings page submits %v, under %v", page.HasSubmit, page.SubmitDenial)
	}
	if name := read.Prop[string]("record.store_name"); name != "Shop" {
		t.Errorf("the page opens on the store name %q, want the default Shop", name)
	}
	client.ActingAs(&staff).PatchJSON(settingsURL, settings).AssertForbidden()

	client.ActingAs(&admin).WithoutRedirects().PatchJSON(settingsURL, settings).AssertRedirect(settingsURL)
	setting, err := models.CurrentSetting(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if setting.StoreName != "Shop & Co" || setting.SupportEmail != "help@example.com" ||
		setting.FreeShippingThreshold == nil || setting.FreeShippingThreshold.Float64() != 50 {
		t.Errorf("the save stored %+v", setting)
	}

	client.ActingAs(&admin).PatchJSON(settingsURL, map[string]any{
		"store_name": "", "support_email": "help", "free_shipping_threshold": "-1",
	}).AssertUnprocessable()
}
