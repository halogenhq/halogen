package panel

import (
	"io/fs"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	redirects "github.com/halogenhq/halogen-redirects/go"

	"demo/admin"
	"demo/models"
	headlinenotice "demo/plugins/headline-notice"
	"demo/tests"
	"demo/write"
)

// The plugin's package carries them beside its bundle.
var noticeSchemas = os.DirFS("../../plugins/headline-notice/resources/js/halogen")

func TestThePluginsConform(t *testing.T) {
	halogentest.AssertPluginConforms(t, admin.Panel(), "redirects", noticeSchemas)
	halogentest.AssertPluginConforms(t, admin.Panel(), "headline-notice", noticeSchemas)
	halogentest.AssertPluginConforms(t, admin.Panel(), "documents", noticeSchemas)
}

func TestBothPanelsBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
	halogentest.AssertPanelBoots(t, write.Panel())
}

func TestThePluginAddedTwiceFailsTheBootNamingIt(t *testing.T) {
	err := admin.Panel().Plugins(redirects.New[models.User]()).Check()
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

func TestWritersReadTheBannerOnPostEditPagesAndGuestsGetNone(t *testing.T) {
	client := tests.New(t)
	author := tests.As(t, client, models.RoleAuthor)
	dashboard := author.Get("/admin/forge").AssertOK()
	hooks := dashboard.Prop[[]map[string]any]("panel.renderHooks")
	if len(hooks) != 1 || hooks[0]["hook"] != "pageHeaderHeadingAfter" || hooks[0]["component"] != "HeadlineNotice" ||
		hooks[0]["props"] != nil || hooks[0]["propsKey"] != "0" ||
		!slices.Equal(hooks[0]["resources"].([]any), []any{"posts"}) || !slices.Equal(hooks[0]["pages"].([]any), []any{"Halogen/Resources/Edit"}) {
		t.Errorf("the author's render hooks are %v", hooks)
	}
	// The host's module loads with every page, and each plugin's with the
	// pages that show what it lists.
	modules := dashboard.Prop[[]schema.AssetModule]("panel.assetModules")
	if len(modules) != 7 || !strings.HasPrefix(modules[0].URL, "/build/halogen-extensions/extensions.js?id=") || len(modules[0].Components) > 0 ||
		!strings.Contains(modules[1].URL, "/vendor/headline-notice/headline-notice.js?id=") ||
		!slices.Equal(modules[1].Components, []string{"HeadlineNotice"}) ||
		!strings.Contains(modules[2].URL, "/vendor/media-library-panel/media-library.js?id=") || len(modules[2].Components) == 0 ||
		!strings.Contains(modules[3].URL, "/vendor/email-texts-panel/email-texts.js?id=") ||
		!slices.Equal(modules[3].Components, []string{"EmailTextsPreview"}) ||
		!strings.Contains(modules[4].URL, "/vendor/maps-panel/maps.js?id=") || len(modules[4].Components) == 0 ||
		!strings.Contains(modules[5].URL, "/vendor/barcodes-panel/barcodes.js?id=") || len(modules[5].Components) != 3 ||
		!strings.Contains(modules[6].URL, "/vendor/signature-panel/signature.js?id=") ||
		len(modules[6].Components) != 2 {
		t.Errorf("the panel loads the modules %v", modules)
	}
	// The banner renders on the pages of posts alone, so the dashboard
	// computes no props for it.
	dashboard.AssertProp("pageHookProps", map[string]any{})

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

func TestThePluginsPagesFileInTheClusterAndTheLinkUnderItsDesk(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	for _, label := range []string{"Trang web", "Search Console"} {
		if _, group := sidebarItem(t, editor, label); group != "Quản trị" {
			t.Errorf("%s is in %q", label, group)
		}
	}
	// The cluster's sub-navigation lists them, and the sidebar doesn't.
	for _, label := range []string{"Chuyển hướng", "Trang không tồn tại"} {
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
	if _, err := halogen.PluginOf[*headlinenotice.Config](client.Context()); err == nil || !strings.Contains(err.Error(), "no panel of the application has a plugin of type *headlinenotice.Config") {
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

func rename(t *testing.T, client *laraveltest.Client, title, to string) models.Post {
	t.Helper()
	ctx := client.Context()
	post := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: tests.Staff(t, ctx, models.RoleEditor).ID, Title: title}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &post, db.Values{"title": to}); err != nil {
		t.Fatal(err)
	}

	return post
}

func TestTheBannerOfAPostsEditPageListsItsOwnOldLinks(t *testing.T) {
	client := tests.New(t)
	renamed := rename(t, client, "Rust in 2026", "Rust in 2027")
	rename(t, client, "Go in 2026", "Go in 2027")

	edit := tests.As(t, client, models.RoleEditor).Get("/admin/forge/posts/" + strconv.FormatInt(renamed.ID, 10) + "/edit").AssertOK()
	described, err := fs.ReadFile(noticeSchemas, "headline-notice.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	props := halogentest.AssertRenderHookProps(t, edit, "HeadlineNotice", described).(map[string]any)
	if links, ok := props["oldLinks"].([]any); props["postPath"] != "/read/" || !ok || !slices.Equal(links, []any{"/read/forge/rust-in-2026"}) {
		t.Errorf("the banner's props are %v", props)
	}

	// The page shows the banner, so it loads the plugin's stylesheet, after the panel's.
	theme, plugin := strings.Index(edit.Body, "theme.css?id="), strings.Index(edit.Body, "/vendor/headline-notice/headline-notice.css?id=")
	if theme < 0 || plugin < theme {
		t.Errorf("the plugin's stylesheet, at %d, doesn't follow the panel's, at %d", plugin, theme)
	}
	client.Client.NewBrowser().Get("/vendor/headline-notice/headline-notice.css").AssertOK()
}

func TestAPluginsModuleLoadsWithThePagesThatShowItsComponents(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	photos := regexp.MustCompile(`href="[^"]*/vendor/media-library-panel/`)
	dashboard := admin.Get("/admin/forge").AssertOK().Body
	if photos.MatchString(dashboard) || !strings.Contains(dashboard, `<meta name="halogen-module-stylesheets" content="">`) {
		t.Errorf("the dashboard, which shows no photos, loads the Media library plugin's module:\n%s", dashboard)
	}
	meetup := admin.Get("/admin/forge/meetups/6/edit").AssertOK().Body
	for _, want := range []*regexp.Regexp{
		regexp.MustCompile(`<link rel="modulepreload" href="[^"]*/vendor/media-library-panel/media-library\.js\?id=`),
		regexp.MustCompile(`<link rel="stylesheet" href="[^"]*/vendor/media-library-panel/media-library\.css\?id=`),
	} {
		if !want.MatchString(meetup) {
			t.Errorf("the meetup's form, which shows its photos, doesn't hold %s:\n%s", want, meetup)
		}
	}
}
