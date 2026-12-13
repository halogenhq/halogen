package panel

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"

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

func TestMakeWebsiteCluster(t *testing.T) {
	root := t.TempDir()
	public, err := filepath.Abs("../../public")
	if err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(public, filepath.Join(root, "public")); err != nil {
		t.Fatal(err)
	}
	client := tests.New(t, laraveltest.Env(map[string]string{"APP_BASE_PATH": root}))
	client.Command("make:halogen-cluster Website").AssertSuccessful()
	declaration, err := os.ReadFile(filepath.Join(root, "admin", "website_cluster.go"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(declaration), `var WebsiteCluster = halogen.NewCluster("Website")`) {
		t.Fatalf("generated cluster: %s", declaration)
	}
}
