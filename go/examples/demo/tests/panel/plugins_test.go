package panel

import (
	"bytes"
	"context"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	laravelschema "go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/database/migrations"
	"demo/models"
	"demo/tests"
	"redirects"
)

// redirectsSchemas are the schemas of the Redirects plugin's components'
// props, which the plugin's module carries beside its bundle.
var redirectsSchemas = os.DirFS("../../plugins/redirects/resources/js/halogen")

func TestTheRedirectsPluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, admin.Panel(), "redirects", redirectsSchemas)
}

// The plugin's bundle is built once, in the Rust crate, and the Go module
// carries a copy of it and of its props' schemas.
func TestThePluginsBundleIsTheRustCrates(t *testing.T) {
	crate := filepath.Join("..", "..", "..", "..", "..", "rust", "examples", "demo", "plugins", "redirects")
	for _, dir := range []string{"dist", filepath.Join("resources", "js", "halogen")} {
		copied := os.DirFS(filepath.Join("..", "..", "plugins", "redirects", dir))
		names, err := fs.Glob(copied, "*")
		if err != nil {
			t.Fatal(err)
		}
		for _, name := range names {
			ours, err := fs.ReadFile(copied, name)
			if err != nil {
				t.Fatal(err)
			}
			theirs, err := os.ReadFile(filepath.Join(crate, dir, name))
			if err != nil {
				t.Fatal(err)
			}
			if !bytes.Equal(ours, theirs) {
				t.Errorf("plugins/redirects/%s/%s isn't the crate's: copy it from %s", dir, name, crate)
			}
		}
		crateFiles, err := filepath.Glob(filepath.Join(crate, dir, "*"))
		if err != nil {
			t.Fatal(err)
		}
		for _, file := range crateFiles {
			name := filepath.Base(file)
			if dir == "dist" || strings.HasSuffix(name, ".schema.json") {
				if !slices.Contains(names, name) {
					t.Errorf("plugins/redirects/%s has no copy of the crate's %s", dir, name)
				}
			}
		}
	}
}

func TestThePluginAddedTwiceFailsTheBootNamingIt(t *testing.T) {
	err := admin.Panel().Plugins(redirects.New[models.User](admin.Posts(), nil)).Check()
	if want := "the redirects plugin (*redirects.Plugin[demo/models.User]) is added twice: add it once"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}
}

func TestASlugThatThePluginTakesFailsTheBootNamingIt(t *testing.T) {
	err := admin.Panel().Resources(admin.Categories().Slug("redirects").Cluster(admin.Website)).Check()
	if want := "has two resources with the slug website/redirects"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}
}

func TestWritersReadTheRedirectsBannerOnPostEditPagesAndGuestsGetNone(t *testing.T) {
	client := tests.New(t)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author")
	dashboard := author.Get("/admin/forge").AssertOK()
	hooks := dashboard.Prop[[]map[string]any]("panel.renderHooks")
	if len(hooks) != 1 || hooks[0]["hook"] != "pageHeaderHeadingAfter" || hooks[0]["component"] != "RedirectsNotice" ||
		hooks[0]["props"] != nil || hooks[0]["propsKey"] != "0" ||
		!slices.Equal(hooks[0]["resources"].([]any), []any{"posts"}) || !slices.Equal(hooks[0]["pages"].([]any), []any{"Halogen/Resources/Edit"}) {
		t.Errorf("the author's render hooks are %v", hooks)
	}
	modules := dashboard.Prop[[]string]("panel.assetModules")
	if len(modules) != 2 || !strings.HasPrefix(modules[0], "/build/halogen-extensions/extensions.js?id=") || !strings.Contains(modules[1], "/vendor/redirects/redirects.js?id=") {
		t.Errorf("the panel loads the modules %v", modules)
	}

	// The page header's hooks are the staff's: the login page renders only
	// the document's and the form's.
	client.Client.NewBrowser().Get("/admin/login").AssertOK().AssertPropMissing("panel.renderHooks")
}

// staff returns the first staff member of role.
func staff(t *testing.T, client *laraveltest.Client, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// signedIn returns a browser of user past their second factor.
func signedIn(client *laraveltest.Client, user *models.User) *webtest.Client {
	return client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, user)
	}).Client
}

// sidebarItem returns the sidebar's item labeled label that role sees, and
// the label of its group.
func sidebarItem(t *testing.T, browser *webtest.Client, label string) (*schema.NavigationItem, string) {
	t.Helper()
	for group, desk := range sidebar(t, browser.Get("/admin/forge").AssertOK()) {
		for _, item := range desk.Items {
			if item.Label == label {
				return &item, group
			}
		}
	}

	return nil, ""
}

func TestTheEditorsFindLostLinksInSearchConsole(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	console, _ := sidebarItem(t, actAs(client.Client.NewBrowser(), "editor"), "Search Console")
	if console == nil || console.URL != "https://search.google.com/search-console/index?resource_id=https://theforge.example/" ||
		console.ShouldOpenURLInNewTab == nil || !*console.ShouldOpenURLInNewTab || console.Icon != "search-check" {
		t.Errorf("the editor's Search Console is %+v", console)
	}
	if console, _ := sidebarItem(t, actAs(client.Client.NewBrowser(), "viewer"), "Search Console"); console != nil {
		t.Errorf("viewers keep no links, but see %+v", console)
	}
}

func TestThePluginsLinkFilesUnderTheDeskOfTheClusterThatHoldsItsPages(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	for _, label := range []string{"Website", "Search Console"} {
		if _, group := sidebarItem(t, editor, label); group != "Administration" {
			t.Errorf("%s is in %q", label, group)
		}
	}
	// The cluster's sub-navigation lists them, and the sidebar doesn't.
	for _, label := range []string{"Redirects", "Check a link"} {
		if item, group := sidebarItem(t, editor, label); item != nil {
			t.Errorf("%s is in the sidebar's %q", label, group)
		}
	}
}

func TestThePluginsCodeReadsThePluginThatThePanelAdded(t *testing.T) {
	client := tests.New(t)
	if _, err := halogen.PluginOf[*redirects.Plugin[models.User]](client.Context()); err != nil {
		t.Error(err)
	}
	if _, err := halogen.PluginOf[*redirects.Config](client.Context()); err == nil || !strings.Contains(err.Error(), "no panel of the application has a plugin of type *redirects.Config") {
		t.Errorf("a type that no panel adds as a plugin reads %v", err)
	}
}

func TestThePluginsStylesheetFollowsThePanels(t *testing.T) {
	client := tests.New(t)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author")
	html := author.Get("/admin/forge").AssertOK().Body
	theme, plugin := strings.Index(html, "theme.css?id="), strings.Index(html, `/vendor/redirects/redirects.css?id=`)
	if theme < 0 || plugin < theme {
		t.Errorf("the plugin's stylesheet, at %d, doesn't follow the panel's, at %d", plugin, theme)
	}
	client.Client.NewBrowser().Get("/vendor/redirects/redirects.css").AssertOK()
}

func TestTheBrokenLinksDownloadIsTheEditors(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	for _, redirect := range []redirects.Redirect{
		{FromPath: "/posts/rust-weekly", ToPath: "/posts/rust-in-2027"},
		{FromPath: "/posts/alive", ToPath: "/posts/" + post(t, client, staff(t, client, models.RoleAuthor), "Live", true).Slug},
	} {
		if err := model.Create(ctx, &redirect); err != nil {
			t.Fatal(err)
		}
	}
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")

	client.Client.NewBrowser().WithoutRedirects().Get("/admin/redirects/broken-links").AssertRedirect("/admin/login")
	actAs(client.Client.NewBrowser(), "author").Get("/admin/redirects/broken-links").AssertForbidden()
	download := actAs(client.Client.NewBrowser(), "editor").Get("/admin/redirects/broken-links").AssertOK().
		AssertHeader("Content-Type", "text/csv; charset=utf-8")
	if want := "from_path,to_path\n/posts/rust-weekly,/posts/rust-in-2027\n"; download.Body != want {
		t.Errorf("the download is %q, want %q", download.Body, want)
	}
}

func TestTheEditorsNoticeCountsTheRedirectsThatLeadNowhere(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if err := model.Create(ctx, &redirects.Redirect{FromPath: "/posts/rust-weekly", ToPath: "/posts/rust-in-2027"}); err != nil {
		t.Fatal(err)
	}
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	page := actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge").AssertOK().AssertPropMissing("renderHookProps")
	hooks := page.Prop[[]map[string]any]("panel.renderHooks")
	notice := slices.IndexFunc(hooks, func(hook map[string]any) bool { return hook["component"] == "BrokenLinksNotice" })
	if notice < 0 || hooks[notice]["hook"] != "sidebarNavEnd" || hooks[notice]["props"] != nil {
		t.Fatalf("the editor's render hooks are %v", hooks)
	}
	described, err := fs.ReadFile(redirectsSchemas, "broken-links-notice.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	props := halogentest.AssertRenderHookProps(t, page, "BrokenLinksNotice", described).(map[string]any)
	if props["count"] != float64(1) || !strings.HasSuffix(props["url"].(string), "/admin/redirects/broken-links") {
		t.Errorf("the notice's props are %v", props)
	}

	// A writer keeps no links, so neither the notice nor its props are
	// theirs.
	page = actAs(client.Client.NewBrowser(), "author").Get("/admin/forge").AssertOK()
	if slices.ContainsFunc(page.Prop[[]map[string]any]("panel.renderHooks"), func(hook map[string]any) bool { return hook["component"] == "BrokenLinksNotice" }) {
		t.Error("the author gets the editors' notice")
	}
	page.ReloadOnly("renderHookProps").AssertProp("renderHookProps", map[string]any{})
}

func TestTheRedirectsBannerOnAPostsEditPageListsThatPostsOwnOldLinks(t *testing.T) {
	client := tests.New(t)
	author := staff(t, client, models.RoleAuthor)
	browser := signedIn(client, author)
	renamed, other := post(t, client, author, "Rust in 2026", false), post(t, client, author, "Go in 2026", false)
	for _, rename := range []struct {
		post  models.Post
		title string
	}{{renamed, "Rust in 2027"}, {other, "Go in 2027"}} {
		browser.WithoutRedirects().PatchJSON("/admin/forge/posts/"+strconv.FormatInt(rename.post.ID, 10), map[string]any{"title": rename.title}).AssertFound()
	}

	edit := browser.Get("/admin/forge/posts/" + strconv.FormatInt(renamed.ID, 10) + "/edit").AssertOK()
	described, err := fs.ReadFile(redirectsSchemas, "redirects-notice.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	props := halogentest.AssertRenderHookProps(t, edit, "RedirectsNotice", described).(map[string]any)
	if props["postPath"] != "/posts/" || !slices.Equal(props["oldLinks"].([]any), []any{"/posts/rust-in-2026"}) {
		t.Errorf("the banner's props are %v", props)
	}

	// The banner renders on the pages of posts alone, so the dashboard
	// computes no props for it.
	browser.Get("/admin/forge").AssertOK().ReloadOnly("renderHookProps").AssertProp("renderHookProps", map[string]any{})
}

// A database of The Forge from before the plugin took the redirects over
// created the table with its key to the posts, under the migration's name
// that the plugin keeps, so the migration that constrains the plugin's table
// finds the key there.
func TestAnUpgradeKeepsTheRedirectsKeyThatTheTableWasCreatedWith(t *testing.T) {
	ctx := tests.New(t).Context()
	constrain := migrations.All[slices.IndexFunc(migrations.All, func(m db.Migration) bool {
		return m.Name == "2026_12_12_090000_constrain_redirects_to_posts"
	})]
	if err := constrain.Run(ctx); err != nil {
		t.Fatalf("the upgrade failed: %v", err)
	}
	keys, err := laravelschema.ForeignKeys(ctx, "redirects")
	if err != nil {
		t.Fatal(err)
	}
	toPosts := slices.DeleteFunc(keys, func(key db.ForeignKeyInfo) bool { return key.ForeignTable != "posts" })
	if len(toPosts) != 1 || toPosts[0].OnDelete != "cascade" {
		t.Errorf("the redirects have the keys %+v to the posts, not the one that cascades", toPosts)
	}
}
