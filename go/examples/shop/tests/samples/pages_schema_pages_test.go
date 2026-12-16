package samples

import (
	"strconv"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/pages/schema-pages/admin"
	"shop/models"
	"shop/policies"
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
	if page.Submit != nil && *page.Submit || page.SubmitDenial == nil || *page.SubmitDenial != "Only an admin changes the store's settings." {
		t.Fatalf("the staff's settings page submits %v, under %v", page.Submit, page.SubmitDenial)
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

func TestAnArrivalEntersTheCatalog(t *testing.T) {
	client := tests.New(t, withPanel(shop.Panel().Pages(admin.ReceiveStockPage())))
	keeper := client.Create(factories.User)
	member := client.Create(factories.User.State(factories.Staff))
	shelved := client.Create(factories.Product)
	browser, staff := client.ActingAs(&keeper).Client, client.ActingAs(&member).Client
	const page = "/admin/receive-stock"
	arrival := map[string]any{"name": "Desk lamp", "sku": shelved.SKU, "category_id": shelved.CategoryID, "price": "49.00"}

	staff.Get(page).AssertForbidden()
	browser.Get(page).AssertOK().AssertInertia("Halogen/Pages/Show")
	if found := browser.GetJSON(page + "/fields/category_id/options").AssertOK().JSON[[]schema.SelectOption](); len(found) == 0 {
		t.Error("the page offers no category")
	}
	browser.From(page).PatchJSON(page, arrival).AssertInvalid("sku")

	arrival["sku"] = "LAMP-01"
	browser.WithoutRedirects().PatchJSON(page, arrival).AssertRedirect(page)
	client.AssertDatabaseHas("products", db.Values{"slug": "desk-lamp", "sku": "LAMP-01", "category_id": shelved.CategoryID})
}

func TestTheLowStockReportListsWhatToReorder(t *testing.T) {
	client := tests.New(t, withPanel(shop.Panel().Pages(admin.LowStockPage())))
	member := client.Create(factories.User.State(factories.Staff))
	low := client.Create(factories.Product, func(p *models.Product) { p.Stock = 0 })
	full := client.Create(factories.Product, func(p *models.Product) { p.Stock = 10 })

	data := halogentest.TableWidgetData[admin.LowStock](t, client.ActingAs(&member).Get("/admin/low-stock").AssertOK())
	if data.Records.Paginator == nil {
		t.Fatalf("the report's records are %+v", data.Records)
	}
	stocks := map[string]string{}
	for _, product := range data.Records.Paginator.Data {
		stocks[string(product["name"])] = string(product["stock"])
	}
	if stocks[strconv.Quote(low.Name)] != "0" {
		t.Errorf("the report lists %v, without %s", stocks, low.Name)
	}
	if _, ok := stocks[strconv.Quote(full.Name)]; ok {
		t.Errorf("the report lists %s, which has ten left", full.Name)
	}
}

func TestAnAdminAloneClearsTheCache(t *testing.T) {
	client := tests.New(t, withPanel(shop.Panel().Pages(admin.SettingsPage())))
	keeper := client.Create(factories.User)
	member := client.Create(factories.User.State(factories.Staff))
	browser, staff := client.ActingAs(&keeper).Client.WithoutRedirects(), client.ActingAs(&member).Client
	const page = "/admin/settings"

	staff.Get(page).AssertOK().AssertPropMissing("actionStates.clear-cache")
	staff.From(page).PostJSON(page+"/actions/clear-cache", map[string]any{}).AssertForbidden()
	if shown := browser.Get(page).AssertOK().Prop[map[string]schema.RecordActionState]("actionStates"); len(shown) != 1 {
		t.Errorf("the admin's page shows %v, want clear-cache alone", shown)
	}
	browser.From(page).PostJSON(page+"/actions/clear-cache", map[string]any{}).AssertFound()
}

func TestTheSettingsWordTheirHeadingForTheUser(t *testing.T) {
	client := tests.New(t, withPanel(halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Pages(admin.WordedSettingsPage())))
	keeper := client.Create(factories.User)
	member := client.Create(factories.User.State(factories.Staff))

	client.ActingAs(&keeper).Get("/admin/settings").AssertOK().
		AssertProp("page.title", "Shop settings").
		AssertProp("page.submitLabel", "Save the settings").
		AssertPropMissing("page.subheading")
	client.ActingAs(&member).Get("/admin/settings").AssertOK().
		AssertProp("page.subheading", "Ask an admin to change these.")
}
