package panel

import (
	"slices"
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
	if got := urls(admin[""].Items); !slices.Equal(got, []string{"/admin/forge/tags"}) {
		t.Errorf("the sidebar leads with %v", got)
	}
	newsroom := admin["Newsroom"]
	if newsroom.Icon != "newspaper" || newsroom.Collapsible == nil || !*newsroom.Collapsible {
		t.Errorf("the Newsroom is %+v", newsroom)
	}
	// Writers start a post from the sidebar, beside the posts, which file
	// their categories under them. The posts' create URL is the route's,
	// with the application's host.
	if got := urls(newsroom.Items); !slices.Equal(got, []string{"/admin/forge/posts", "http://example.com/admin/forge/posts/create"}) {
		t.Errorf("the Newsroom holds %v", got)
	}
	if got := urls(newsroom.Items[0].Children); !slices.Equal(got, []string{"/admin/forge/categories"}) {
		t.Errorf("the posts hold %v", got)
	}
	// The Website cluster, which holds the settings, follows the
	// resources, and the panel's own items follow it.
	administration := admin["Administration"]
	if administration.Collapsed == nil || !*administration.Collapsed || !slices.Equal(urls(administration.Items), []string{"/admin/forge/staff", "/admin/forge/website", "https://analytics.theforge.example"}) {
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
	if got := urls(desks["Administration"].Items); slices.Contains(got, "https://analytics.theforge.example") {
		t.Errorf("the contributor's Administration holds %v", got)
	}
}

func TestTheStyleGuideIsInTheWritersUserMenu(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	// The profile leads every member's user menu, and a writer's ends with
	// their drafts' action in a group of its own.
	contributor := actAs(client.Client.NewBrowser(), "contributor").Get("/admin/forge/posts").AssertOK()
	links := contributor.Prop[[][]schema.MenuItem]("panel.userMenu.groups")
	if len(links) != 2 || len(links[0]) != 2 || links[0][0].Label != "Profile" || links[0][1].Label != "Style guide" || *links[0][1].URL != "https://theforge.example/style-guide" || len(links[1]) != 1 || links[1][0].Label != "Clear my drafts" {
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
