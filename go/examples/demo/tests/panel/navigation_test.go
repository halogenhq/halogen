package panel

import (
	"encoding/json/v2"
	"regexp"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// sidebar returns the groups of the sidebar that a page shares, by label,
// the group without one under "".
func sidebar(t *testing.T, page *webtest.Response) map[string]schema.NavigationGroup {
	t.Helper()
	groups := map[string]schema.NavigationGroup{}
	for _, group := range page.Prop[[]schema.NavigationGroup]("panel.navigation") {
		label := ""
		if group.Label != nil {
			label = *group.Label
		}
		groups[label] = group
	}

	return groups
}

// urls returns the URLs of items, in their order.
func urls(items []schema.NavigationItem) []string {
	var found []string
	for _, item := range items {
		found = append(found, item.URL)
	}

	return found
}

func TestTheSidebarGathersTheResourcesAndItemsAtTheirDesks(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	admin := sidebar(t, actAs(client.Client.NewBrowser(), "admin").Get("/admin/forge/posts").AssertOK())
	if got := urls(admin[""].Items); len(got) != 0 {
		t.Errorf("tags belong under posts, unexpected leading items %v", got)
	}
	newsroom := admin["Newsroom"]
	if newsroom.Icon != "newspaper" || newsroom.Collapsible == nil || !*newsroom.Collapsible {
		t.Errorf("the Newsroom is %+v", newsroom)
	}
	// Writers start a post from the sidebar, beside the posts, which file
	// their categories under them. The posts' create URL is the route's,
	// with the application's host.
	if got := urls(newsroom.Items); !slices.Equal(got, []string{"/admin/forge/posts", "/admin/forge/archived-posts", "http://example.com/admin/forge/posts/create", "/admin/forge/comments", "/admin/forge/media"}) {
		t.Errorf("the Newsroom holds %v", got)
	}
	if got := urls(newsroom.Items[0].Children); !slices.Equal(got, []string{"/admin/forge/categories"}) {
		t.Errorf("the posts hold %v", got)
	}
	// The archive, a clone of the posts, has an icon of its own.
	if archive := newsroom.Items[1]; archive.Icon != "archive" {
		t.Errorf("the archive's item is %+v", archive)
	}
	// The Website cluster, which holds the settings and the Redirects
	// plugin's pages, follows the resources, and the panel's own items and
	// the plugin's link to Search Console follow it.
	administration := admin["Administration"]
	if administration.Collapsed == nil || !*administration.Collapsed || !slices.Equal(urls(administration.Items), []string{"/admin/forge/staff", "/admin/forge/website", "https://analytics.theforge.example", "http://example.com/admin/forge/activity", "https://search.google.com/search-console/index?resource_id=https://theforge.example/"}) {
		t.Errorf("Administration is %+v", administration)
	}
	if analytics := administration.Items[2]; analytics.ShouldOpenURLInNewTab == nil || analytics.ActivePattern != analytics.URL {
		t.Errorf("the analytics are %+v", analytics)
	}
	if got := urls(admin["Events"].Items); !slices.Equal(got, []string{"/admin/forge/meetups", "/admin/forge/venues", "/admin/forge/calendar"}) {
		t.Errorf("Events holds %v", got)
	}
	// The desk's own dashboard leads it.
	if got := urls(admin["Audience"].Items); !slices.Equal(got, []string{"/admin/forge/audience", "/admin/forge/subscribers", "/admin/forge/issues"}) {
		t.Errorf("Audience holds %v", got)
	}

	// A contributor files no post and reads no analytics.
	contributor := actAs(client.Client.NewBrowser(), "contributor").Get("/admin/forge/posts").AssertOK()
	desks := sidebar(t, contributor)
	if posts := desks["Newsroom"].Items[0]; len(posts.Children) > 0 {
		t.Errorf("the contributor's posts hold %v", urls(posts.Children))
	}
	if got := urls(desks["Administration"].Items); slices.Contains(got, "https://analytics.theforge.example") || slices.Contains(got, "http://example.com/admin/forge/activity") {
		t.Errorf("the contributor's Administration holds %v", got)
	}
}

func TestTheStyleGuideIsInTheWritersUserMenu(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	// The profile leads every member's user menu, a writer's links their
	// portal, and ends with their drafts' action in a group of its own.
	contributor := actAs(client.Client.NewBrowser(), "contributor").Get("/admin/forge/posts").AssertOK()
	links := contributor.Prop[[][]schema.MenuItem]("panel.userMenu.groups")
	if len(links) != 2 || len(links[0]) != 3 || links[0][0].Label != "Profile" || links[0][1].Label != "Style guide" || *links[0][1].URL != "https://theforge.example/style-guide" || links[0][2].Label != "Contributor portal" || len(links[1]) != 1 || links[1][0].Label != "Clear my drafts" {
		t.Errorf("the contributor's user menu holds %+v", links)
	}

	links = actAs(client.Client.NewBrowser(), "viewer").Get("/admin/forge/posts").AssertOK().Prop[[][]schema.MenuItem]("panel.userMenu.groups")
	if len(links) != 1 || len(links[0]) != 1 || links[0][0].Label != "Profile" {
		t.Errorf("the viewer's user menu holds %+v", links)
	}
}

func TestThePanelAsksBeforeLeavingUnsavedChanges(t *testing.T) {
	client := tests.New(t)
	halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").
		Get("/admin/forge/posts").
		AssertProp("panel.unsavedChangesAlerts", true)
}

// pageScript is the script that holds a full visit's page.
var pageScript = regexp.MustCompile(`(?s)<script data-page="app" type="application/json">(.*?)</script>`)

// onceProps returns the version of a full visit's page and its once props'
// keys by the prop that each keeps.
func onceProps(t *testing.T, page *webtest.Response) (string, map[string]string) {
	t.Helper()
	match := pageScript.FindStringSubmatch(page.Body)
	if match == nil {
		t.Fatal("the response holds no page")
	}
	var read struct {
		Version   string `json:"version"`
		OnceProps map[string]struct {
			Prop string `json:"prop"`
		} `json:"onceProps"`
	}
	if err := json.Unmarshal([]byte(match[1]), &read); err != nil {
		t.Fatal(err)
	}
	keys := map[string]string{}
	for key, once := range read.OnceProps {
		keys[once.Prop] = key
	}

	return read.Version, keys
}

func TestTheBrowserKeepsTheSidebarFromPageToPage(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	editor := actAs(client.Client.NewBrowser(), "editor")
	version, keys := onceProps(t, editor.Get("/admin/forge/posts").AssertOK())
	for _, prop := range []string{"panel.navigation", "panel.userMenu", "panel.creatableResources"} {
		if !strings.HasPrefix(keys[prop], "halogen.") {
			t.Fatalf("the page keeps %s under %q", prop, keys[prop])
		}
	}
	kept := strings.Join([]string{keys["panel.navigation"], keys["panel.userMenu"], keys["panel.creatableResources"]}, ",")

	// A visit from a page that holds them computes none of them, and still
	// shares the rest of the panel.
	next := editor.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).
		WithHeader("X-Inertia-Except-Once-Props", kept).Get("/admin/forge/tags").AssertOK()
	next.AssertPropMissing("panel.navigation").AssertPropMissing("panel.userMenu").AssertPropMissing("panel.creatableResources").
		AssertProp("panel.path", "/admin/forge")

	// Another member's sidebar is theirs, under a key of their own.
	_, author := onceProps(t, actAs(client.Client.NewBrowser(), "author").Get("/admin/forge/posts").AssertOK())
	if author["panel.navigation"] == keys["panel.navigation"] {
		t.Errorf("the author keeps the editor's sidebar, %s", author["panel.navigation"])
	}
	// The Anvil's items lead under The Anvil.
	_, anvil := onceProps(t, editor.Get("/admin/anvil/posts").AssertOK())
	if anvil["panel.navigation"] == keys["panel.navigation"] {
		t.Errorf("The Anvil keeps The Forge's sidebar, %s", anvil["panel.navigation"])
	}
}
