package panel

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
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
	"demo/write"
	"redirects"
)

// The plugin's module carries them beside its bundle.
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

// The newsroom's, the records' and the portal's catalogs, and those that the
// plugins register: each locale that a catalog holds has every key's message,
// and declares each key that it names.
func TestBothPanelsBootWithEveryCatalogWhole(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
	halogentest.AssertPanelBoots(t, write.Panel())
}

func TestThePluginAddedTwiceFailsTheBootNamingIt(t *testing.T) {
	err := admin.Panel().Plugins(redirects.New[models.User](admin.Posts(admin.Comments(), admin.Tags()), nil)).Check()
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
	author := tests.As(t, client, models.RoleAuthor)
	dashboard := author.Get("/admin/forge").AssertOK()
	hooks := dashboard.Prop[[]map[string]any]("panel.renderHooks")
	if len(hooks) != 1 || hooks[0]["hook"] != "pageHeaderHeadingAfter" || hooks[0]["component"] != "RedirectsNotice" ||
		hooks[0]["props"] != nil || hooks[0]["propsKey"] != "0" ||
		!slices.Equal(hooks[0]["resources"].([]any), []any{"posts"}) || !slices.Equal(hooks[0]["pages"].([]any), []any{"Halogen/Resources/Edit"}) {
		t.Errorf("the author's render hooks are %v", hooks)
	}
	// The host's module loads with every page, and each plugin's with the
	// pages that show what it lists.
	modules := dashboard.Prop[[]schema.AssetModule]("panel.assetModules")
	if len(modules) != 4 || !strings.HasPrefix(modules[0].URL, "/build/halogen-extensions/extensions.js?id=") || len(modules[0].Components) > 0 ||
		!strings.Contains(modules[1].URL, "/vendor/redirects/redirects.js?id=") ||
		!slices.Equal(modules[1].Components, []string{"RedirectsNotice", "BrokenLinksNotice"}) ||
		!strings.Contains(modules[2].URL, "/vendor/tags/halogen-tags.js?id=") || len(modules[2].Components) == 0 ||
		!strings.Contains(modules[3].URL, "/vendor/media-library-panel/media-library.js?id=") || len(modules[3].Components) == 0 {
		t.Errorf("the panel loads the modules %v", modules)
	}
	// The banner renders on the pages of posts alone, so the dashboard
	// computes no props for it.
	dashboard.ReloadOnly("renderHookProps").AssertProp("renderHookProps", map[string]any{})

	// The page header's hooks are the staff's: the login page renders only
	// the document's and the form's.
	client.Client.NewBrowser().Get("/admin/login").AssertOK().AssertPropMissing("panel.renderHooks")
}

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
	console, _ := sidebarItem(t, tests.As(t, client, models.RoleEditor), "Search Console")
	if console == nil || console.URL != "https://search.google.com/search-console/index?resource_id=https://theforge.example/" ||
		console.OpenURLInNewTab == nil || !*console.OpenURLInNewTab || console.Icon != schema.IconSearchCheck {
		t.Errorf("the editor's Search Console is %+v", console)
	}
	if console, _ := sidebarItem(t, tests.As(t, client, models.RoleViewer), "Search Console"); console != nil {
		t.Errorf("viewers keep no links, but see %+v", console)
	}
}

func TestThePluginsLinkFilesUnderTheDeskOfTheClusterThatHoldsItsPages(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	for _, label := range []string{"Trang web", "Search Console"} {
		if _, group := sidebarItem(t, editor, label); group != "Quản trị" {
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

func TestAPluginNamesAUserAsThePanelsUserMenuDoes(t *testing.T) {
	client := tests.New(t)
	editor := &models.User{Name: "Edith", Role: models.RoleEditor}
	name, err := halogen.UserNameOf(client.Context(), editor)
	if err != nil {
		t.Fatal(err)
	}
	if name != "Edith (Editor)" {
		t.Errorf("the plugin names the editor %q", name)
	}
}

// The editors' sidebar shows the broken links notice, so their pages load
// the plugin's module and its stylesheet.
func TestThePluginsStylesheetFollowsThePanels(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	html := editor.Get("/admin/forge").AssertOK().Body
	theme, plugin := strings.Index(html, "theme.css?id="), strings.Index(html, `/vendor/redirects/redirects.css?id=`)
	if theme < 0 || plugin < theme {
		t.Errorf("the plugin's stylesheet, at %d, doesn't follow the panel's, at %d", plugin, theme)
	}
	client.Client.NewBrowser().Get("/vendor/redirects/redirects.css").AssertOK()
}

func TestTheEditorsNoticeCountsTheRedirectsThatLeadNowhere(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if err := model.Create(ctx, &redirects.Redirect{FromPath: "/posts/rust-weekly", ToPath: "/posts/rust-in-2027"}); err != nil {
		t.Fatal(err)
	}
	page := tests.As(t, client, models.RoleEditor).Get("/admin/forge").AssertOK().AssertPropMissing("renderHookProps")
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
	// The editor reads Vietnamese.
	if props["lead"] != "1 chuyển hướng không dẫn đến đâu." || props["download"] != "Tải danh sách về" {
		t.Errorf("the notice's words are %v", props)
	}

	// A writer keeps no links, so neither the notice nor its props are
	// theirs.
	page = tests.As(t, client, models.RoleAuthor).Get("/admin/forge").AssertOK()
	if slices.ContainsFunc(page.Prop[[]map[string]any]("panel.renderHooks"), func(hook map[string]any) bool { return hook["component"] == "BrokenLinksNotice" }) {
		t.Error("the author gets the editors' notice")
	}
	page.ReloadOnly("renderHookProps").AssertProp("renderHookProps", map[string]any{})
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

func TestAPluginsModuleLoadsWithThePagesThatShowItsComponents(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	tags := regexp.MustCompile(`href="[^"]*/vendor/tags/`)
	dashboard := admin.Get("/admin/forge").AssertOK().Body
	if tags.MatchString(dashboard) || !strings.Contains(dashboard, `<meta name="halogen-module-stylesheets" content="">`) {
		t.Errorf("the dashboard, which shows no tags, loads the Tags plugin's module:\n%s", dashboard)
	}
	meetup := admin.Get("/admin/forge/meetups/6/edit").AssertOK().Body
	for _, want := range []*regexp.Regexp{
		regexp.MustCompile(`<link rel="modulepreload" href="[^"]*/vendor/tags/halogen-tags\.js\?id=`),
		regexp.MustCompile(`<link rel="stylesheet" href="[^"]*/vendor/tags/halogen-tags\.css\?id=`),
	} {
		if !want.MatchString(meetup) {
			t.Errorf("the meetup's form, which shows its topics, doesn't hold %s:\n%s", want, meetup)
		}
	}
}
