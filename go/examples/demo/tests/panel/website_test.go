package panel

import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestTheWebsiteClusterLeadsToTheSettingsUnderItsOwnPath(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	admin := actAs(client.Client.NewBrowser(), "admin")

	// The cluster's own path leads to its first page that the user may
	// open.
	admin.Get("/admin/forge/website").AssertRedirect("/admin/forge/website/settings")
	page := admin.Get("/admin/forge/website/settings").AssertOK()
	if slug := page.Prop[string]("page.slug"); slug != "website/settings" {
		t.Errorf("the settings are at %q", slug)
	}
	// The settings lead the sub-navigation, before the Redirects plugin's
	// list and page.
	items := page.Prop[[]schema.SubNavigationItem]("subNavigation")
	if len(items) != 3 || items[0].URL != "/admin/forge/website/settings" || items[0].IsActive == nil || !*items[0].IsActive ||
		items[1].URL != "/admin/forge/website/redirects" || items[2].URL != "/admin/forge/website/check-link" {
		t.Errorf("the sub-navigation is %+v", items)
	}
	crumbs := page.Prop[[]schema.Breadcrumb]("breadcrumbs")
	if len(crumbs) != 2 || crumbs[0].Title != "Website" || crumbs[0].URL == nil || *crumbs[0].URL != "/admin/forge/website" || crumbs[1].URL != nil {
		t.Errorf("the breadcrumbs are %+v", crumbs)
	}
	// The settings take no item of their own beside the cluster's.
	items2 := sidebar(t, page)["Administration"].Items
	if slices.ContainsFunc(items2, func(item schema.NavigationItem) bool { return item.URL == "/admin/forge/website/settings" }) {
		t.Errorf("Administration holds the settings' own item: %v", urls(items2))
	}
}
