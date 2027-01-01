package panel

import (
	"encoding/json/v2"
	"maps"
	"regexp"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// The group without a label is under "".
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

func urls(items []schema.NavigationItem) []string {
	var found []string
	for _, item := range items {
		found = append(found, item.URL)
	}

	return found
}

func TestTheSidebarGathersTheResourcesAndItemsAtTheirDesks(t *testing.T) {
	client := tests.New(t)

	page := tests.As(t, client, models.RoleAdmin).Get("/admin/forge/posts").AssertOK()
	admin := sidebar(t, page)
	// The panel's own items are all at their desks, and the saved screens
	// follow the desks, in the assistant's group.
	if leading, ok := admin[""]; ok {
		t.Errorf("tags belong under posts, unexpected leading items %v", urls(leading.Items))
	}
	groups := page.Prop[[]schema.NavigationGroup]("panel.navigation")
	if last := groups[len(groups)-1]; last.Label == nil || *last.Label != "Assistant" || len(last.Items) != 1 || last.Items[0].Label != "Screens" {
		t.Errorf("the last group is %+v", last)
	}
	newsroom := admin["Newsroom"]
	if newsroom.Icon != schema.IconNewspaper || newsroom.Collapsible == nil || !*newsroom.Collapsible {
		t.Errorf("the Newsroom is %+v", newsroom)
	}
	// Writers start a post from the sidebar, beside the posts, which file
	// their categories under them. The posts' create URL is the route's,
	// with the application's host.
	if got := urls(newsroom.Items); !slices.Equal(got, []string{"/admin/forge/posts", "/admin/forge/archived-posts", "http://example.com/admin/forge/posts/create", "/admin/forge/comments", "/admin/forge/media"}) {
		t.Errorf("the Newsroom holds %v", got)
	}
	if create := newsroom.Items[2]; create.ActivePattern != "/admin/forge/posts/create" {
		t.Errorf("the create page's item is current on %q", create.ActivePattern)
	}
	if got := urls(newsroom.Items[0].Children); !slices.Equal(got, []string{"/admin/forge/categories"}) {
		t.Errorf("the posts hold %v", got)
	}
	// The archive, a clone of the posts, has an icon of its own.
	if archive := newsroom.Items[1]; archive.Icon != schema.IconArchive {
		t.Errorf("the archive's item is %+v", archive)
	}
	// The Roles page follows the staff and the backups, and the writers' fee
	// statements are on the Documents page after it. The Website cluster
	// holds the settings and the Redirects plugin's pages, and the Operations
	// cluster the queue's. The panel's own items and the plugin's link to
	// Search Console close the desk.
	administration := admin["Administration"]
	if administration.Collapsed == nil || !*administration.Collapsed || !slices.Equal(urls(administration.Items), []string{"/admin/forge/staff", "/admin/forge/backups", "/admin/forge/roles", "/admin/forge/generated-documents", "/admin/forge/website", "/admin/forge/health", "/admin/forge/operations", "https://analytics.google.com/", "http://example.com/admin/forge/activity", "https://search.google.com/search-console/index?resource_id=https://theforge.example/"}) {
		t.Errorf("Administration is %+v", administration)
	}
	if analytics := administration.Items[7]; analytics.OpenURLInNewTab == nil || analytics.ActivePattern != analytics.URL {
		t.Errorf("the analytics are %+v", analytics)
	}
	if got := urls(admin["Events"].Items); !slices.Equal(got, []string{"/admin/forge/meetups", "/admin/forge/venues", "/admin/forge/topics", "/admin/forge/media-library"}) {
		t.Errorf("Events holds %v", got)
	}
	// The desk's own dashboard leads it, and the Email texts plugin's page closes it.
	if got := urls(admin["Audience"].Items); !slices.Equal(got, []string{"/admin/forge/audience", "/admin/forge/subscribers", "/admin/forge/issues", "/admin/forge/confirm-subscription"}) {
		t.Errorf("Audience holds %v", got)
	}

	// A contributor files no post and reads no analytics, at desks headed in
	// their Vietnamese.
	contributor := tests.As(t, client, models.RoleContributor).Get("/admin/forge/posts").AssertOK()
	desks := sidebar(t, contributor)
	if posts := desks["Tòa soạn"].Items[0]; len(posts.Children) > 0 {
		t.Errorf("the contributor's posts hold %v", urls(posts.Children))
	}
	if got := urls(desks["Quản trị"].Items); len(got) == 0 || slices.Contains(got, "https://analytics.google.com/") || slices.Contains(got, "http://example.com/admin/forge/activity") {
		t.Errorf("the contributor's Administration holds %v", got)
	}
}

func TestTheStyleGuideIsInTheWritersUserMenu(t *testing.T) {
	client := tests.New(t)

	// The profile leads every member's user menu, a writer's links their
	// portal, and ends with their drafts' action in a group of its own, each
	// in the contributor's Vietnamese.
	contributor := tests.As(t, client, models.RoleContributor).Get("/admin/forge/posts").AssertOK()
	links := contributor.Prop[[][]schema.MenuItem]("panel.userMenu.groups")
	if len(links) != 2 || len(links[0]) != 3 || links[0][0].Label != "Hồ sơ" || links[0][1].Label != "Hướng dẫn văn phong" || *links[0][1].URL != "/style-guide" || links[0][2].Label != "Cổng cộng tác viên" || len(links[1]) != 1 || links[1][0].Label != "Xóa bản nháp của tôi" {
		t.Errorf("the contributor's user menu holds %+v", links)
	}
	if page := client.Get("/style-guide").AssertOK(); !strings.Contains(page.Body, "House style") {
		t.Errorf("the style guide is %s", page.Body)
	}

	links = tests.As(t, client, models.RoleViewer).Get("/admin/forge/posts").AssertOK().Prop[[][]schema.MenuItem]("panel.userMenu.groups")
	if len(links) != 1 || len(links[0]) != 1 || links[0][0].Label != "Profile" {
		t.Errorf("the viewer's user menu holds %+v", links)
	}
}

var pageScript = regexp.MustCompile(`(?s)<script data-page="app" type="application/json">(.*?)</script>`)

// The once props' keys are by the prop that each keeps.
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

// A visit from the page that gave the once props under keys.
func visit(browser *webtest.Client, version string, keys map[string]string, url string) *webtest.Response {
	return browser.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).
		WithHeader("X-Inertia-Except-Once-Props", strings.Join(slices.Sorted(maps.Values(keys)), ",")).Get(url).AssertOK()
}

func TestAMembersSidebarFollowsTheirRoleAndNotTheirOtherAttributes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.Staff(t, ctx, models.RoleAuthor)
	browser := tests.AsUser(client, author)
	version, keys := onceProps(t, browser.Get("/admin/forge/comments").AssertOK())

	// Nothing in the sidebar reads the author's bio.
	if err := model.Update(ctx, author, db.Values{"bio": "Writes on databases."}); err != nil {
		t.Fatal(err)
	}
	visit(browser, version, keys, "/admin/forge/comments").
		AssertPropMissing("panel.navigation").AssertPropMissing("panel.userMenu").AssertPropMissing("panel.creatableResources")

	// A contributor files no post.
	if err := model.Update(ctx, author, db.Values{"role": models.RoleContributor}); err != nil {
		t.Fatal(err)
	}
	desks := sidebar(t, visit(tests.AsUser(client, author), version, keys, "/admin/forge/comments"))
	if posts := desks["Newsroom"].Items[0]; posts.URL != "/admin/forge/posts" || len(posts.Children) > 0 {
		t.Errorf("the contributor's posts are %+v", posts)
	}

	// The Anvil's items lead under The Anvil.
	editor := tests.As(t, client, models.RoleEditor)
	version, keys = onceProps(t, editor.Get("/admin/forge/posts").AssertOK())
	anvil := sidebar(t, visit(editor, version, keys, "/admin/anvil/posts"))
	if posts := anvil["Tòa soạn"].Items[0]; posts.URL != "/admin/anvil/posts" {
		t.Errorf("The Anvil's posts are %+v", posts)
	}
}

func TestTheFirstPaintDrawsThePostsIconAndShowsCategoriesUnderThem(t *testing.T) {
	page := tests.As(t, tests.New(t), models.RoleEditor).Get("/admin/forge").AssertOK()
	// Lucide's newspaper ends with its picture, and the editor reads the panel in Vietnamese.
	want := `<rect height="4" rx="1" width="8" x="10" y="6"/></svg>Bài viết</div><div class="item child">Chuyên mục</div>`
	if !strings.Contains(page.Body, want) {
		t.Errorf("the first paint doesn't hold %s:\n%s", want, page.Body)
	}
}

func TestTheFirstPaintTitlesThePostsAndAPost(t *testing.T) {
	editor := tests.As(t, tests.New(t), models.RoleEditor)
	for path, title := range map[string]string{
		"/admin/forge/posts":        "Bài viết",
		"/admin/forge/posts/1":      "Rust 1.92 in practice",
		"/admin/forge/posts/1/edit": "Rust 1.92 in practice",
	} {
		page := editor.Get(path).AssertOK()
		if want := `<div class="title"><bdi>` + title + `</bdi></div>`; !strings.Contains(page.Body, want) {
			t.Errorf("the first paint of %s doesn't hold %s:\n%s", path, want, page.Body)
		}
	}
}
