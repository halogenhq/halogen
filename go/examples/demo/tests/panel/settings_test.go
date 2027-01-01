package panel

import (
	"context"
	"fmt"
	"net/http"
	"net/url"
	"testing"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	settings "github.com/halogenhq/halogen-settings/go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// publication returns the publication's settings as the plugin keeps them.
func publication(t *testing.T, ctx context.Context) admin.Settings {
	t.Helper()
	group, err := settings.Load[admin.Settings](ctx)
	if err != nil {
		t.Fatal(err)
	}

	return *group
}

func TestOnlyTheEditorsSaveTheSettingsThatTheirReadersSee(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	input := map[string]any{
		"site_name": "The Forge Weekly", "tagline": nil, "contact_email": "newsroom@example.com",
		"comments_enabled_by_default": false, "structured_data": nil,
	}

	viewer := tests.As(t, client, models.RoleViewer)
	page := viewer.Get("/admin/forge/website/settings").AssertOK().Prop[schema.Page]("page")
	if page.Submit != nil || page.SubmitDenial == nil || *page.SubmitDenial != "Only editors change the settings" {
		t.Fatalf("a viewer's settings page submits %v, under %v", page.Submit, page.SubmitDenial)
	}
	viewer.WithHeader("If-Match", "*").PatchJSON("/admin/forge/website/settings", input).AssertForbidden()
	if !sidebarHas(viewer.Get("/admin/forge").AssertOK().Prop[schema.Panel]("panel"), "Website") {
		t.Error("the sidebar hides the settings from a viewer, who reads them")
	}

	moderator := tests.As(t, client, models.RoleModerator)
	moderator.Get("/admin/forge/website/settings").AssertForbidden()
	if sidebarHas(moderator.Get("/admin/forge").AssertOK().Prop[schema.Panel]("panel"), "Trang web") {
		t.Error("the sidebar shows the settings to a moderator, who may not open them")
	}

	editor := tests.As(t, client, models.RoleEditor)
	editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/website/settings", input).AssertRedirect("/admin/forge/website/settings")
	if saved := publication(t, ctx); saved.SiteName != "The Forge Weekly" || saved.Tagline != nil || saved.CommentsEnabledByDefault {
		t.Errorf("the save stored %+v", saved)
	}
	editor.WithHeader("If-Match", "*").PatchJSON("/admin/forge/website/settings", map[string]any{"site_name": "", "contact_email": "newsroom"}).AssertUnprocessable()
}

func TestASettingsSaveThatAnotherOvertookWritesNothingAndBringsTheirs(t *testing.T) {
	client := tests.New(t)
	const page = "/admin/forge/website/settings"
	input := func(siteName string) map[string]any {
		return map[string]any{
			"site_name": siteName, "tagline": nil, "contact_email": "newsroom@example.com",
			"comments_enabled_by_default": true, "structured_data": nil,
		}
	}
	editor := tests.As(t, client, models.RoleEditor)
	// The page reads the group's row. The group's Load would answer this
	// test's second read from its first, which the context's memo keeps for
	// as long as the test runs.
	saved := func() string { return editor.Get(page).AssertOK().Prop[string]("record.site_name") }
	opened := editor.Get(page).AssertOK().Prop[string]("record.$version")

	// Both saves share a session, and the first one's toast waits in it until its page shows.
	editor.From(page).WithHeader("If-Match", opened).PatchJSON(page, input("The Anvil")).AssertOK()
	late := editor.From(page).WithHeader("If-Match", opened).PatchJSON(page, input("The Kiln")).AssertOK()
	halogentest.AssertNotNotified(t, late)
	conflict := late.Flash[schema.Conflict]("conflict")
	if theirs := string(conflict.Theirs["site_name"]); theirs != `"The Anvil"` || saved() != "The Anvil" {
		t.Fatalf("the late save brought %s and left %s", theirs, saved())
	}

	// The merged save names the version that the conflict brought.
	editor.WithoutRedirects().WithHeader("If-Match", string(conflict.Version)).PatchJSON(page, input("The Kiln")).AssertRedirect(page)
	if name := saved(); name != "The Kiln" {
		t.Errorf("the merged save left %s", name)
	}
}

func TestAPortraitUploadsForTheProfileAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.As(t, client, models.RoleAuthor)
	upload := func(page, field string) *webtest.Response {
		return author.WithHeader("Accept", "application/json").
			Upload("/admin/forge/uploads?"+url.Values{"page": {page}, "field": {field}}.Encode(), nil, webtest.FakeImage("file", "portrait.png", 400, 400))
	}

	upload("website/settings", "site_name").AssertForbidden()
	upload("profile", "bio").AssertNotFound()
	token := upload("profile", "avatar").AssertOK().JSON[map[string]string]()["token"]

	author.WithHeader("Referer", "/admin/forge/profile").PatchJSON("/admin/forge/profile", map[string]any{
		"name": "An Pham", "email": "author@example.com", "avatar": token, "bio": nil, "locale": "en",
	}).AssertOK()
	user, err := model.Query[models.User]().WhereEq("email", "author@example.com").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if user.Avatar == nil {
		t.Fatal("the profile kept no portrait")
	}
	if exists, err := storage.Use("public").Exists(ctx, *user.Avatar); err != nil || !exists {
		t.Errorf("the portrait %s isn't on the public disk: %v", *user.Avatar, err)
	}
}

func TestTheSettingsToolsShowAsTheEditorsMayRunThem(t *testing.T) {
	client := tests.New(t)

	editor := tests.As(t, client, models.RoleEditor)
	page := editor.Get("/admin/forge/website/settings")
	halogentest.ReadFormPage(t, page)
	page.AssertOK().
		// The tools share one menu, named in the editor's Vietnamese.
		AssertProp("page.headerActions.0.label", "Công cụ").
		AssertProp("page.headerActions.0.group.0.name", "purge-cache").
		AssertProp("page.headerActions.0.group.0.requiresConfirmation", true).
		AssertProp("actionStates.purge-cache", map[string]any{}).
		AssertProp("page.form.components.0.children.2.hintActions.0.name", "send-test-email").
		AssertProp("formActions.send-test-email", map[string]any{})

	// A viewer reads the settings, and sees the purge disabled under the
	// submit's reason, and no test email to send.
	viewer := tests.As(t, client, models.RoleViewer)
	viewer.Get("/admin/forge/website/settings").AssertOK().
		AssertProp("actionStates.purge-cache", map[string]any{"disabled": true, "tooltip": "Only editors change the settings"}).
		AssertProp("formActions", map[string]any{})
}

func TestPurgingTheCacheStartsANewGenerationOfTheWebsitesPages(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	generation := func() int64 {
		t.Helper()
		value, _, err := cache.Get[int64](ctx, admin.PageCacheGeneration)
		if err != nil {
			t.Fatal(err)
		}
		return value
	}

	editor := tests.As(t, client, models.RoleEditor).From("/admin/forge/website/settings")
	purged := halogentest.CallResourceAction(editor, "/admin/forge/website/settings", "purge-cache", nil)
	halogentest.AssertNotified(t, purged, schema.StatusSuccess, "Đã xóa bộ nhớ đệm của trang web")
	if got := generation(); got != 1 {
		t.Fatalf("the website's pages are of generation %d", got)
	}
	halogentest.CallResourceAction(editor, "/admin/forge/website/settings", "purge-cache", nil).AssertOK()
	if got := generation(); got != 2 {
		t.Fatalf("the website's pages are of generation %d", got)
	}

	viewer := tests.As(t, client, models.RoleViewer)
	halogentest.CallResourceAction(viewer, "/admin/forge/website/settings", "purge-cache", nil).AssertForbidden()
	if got := generation(); got != 2 {
		t.Errorf("a viewer's purge left the pages of generation %d", got)
	}
}

// Rebuilding the search index runs from the page's header on the search
// queue, as one job on no record that puts every post of the title back,
// and none of its sister title's, then tells the editor how many it holds.
// A second rebuild meanwhile is refused. The editor reads the panel in
// Vietnamese, the action's label from The Forge's lang file included.
func TestTheSearchIndexIsRebuiltOnTheQueueForTheTitlesPosts(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	posts, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).OrderBy("id").Get(ctx)
	if err != nil || len(posts) < 2 {
		t.Fatalf("the seed has %d posts of The Forge: %v", len(posts), err)
	}
	elsewhere, err := model.Query[models.Post]().Where("publication_id", "<>", forge.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor).From("/admin/forge/website/settings")
	rebuild := func() *webtest.Response {
		return halogentest.CallResourceAction(editor, "/admin/forge/website/settings", "rebuild-search-index", nil)
	}

	rebuild().
		AssertRedirect("/admin/forge/website/settings").
		AssertProp("queuedRuns.0.label", "Xây dựng lại chỉ mục tìm kiếm")
	halogentest.AssertNotified(t, rebuild(), schema.StatusWarning, "Xây dựng lại chỉ mục tìm kiếm đang chạy rồi")
	if batches := fake.Batches(); len(batches) != 1 || batches[0].Queue != "search" {
		t.Fatalf("the rebuilds queued %d batches", len(batches))
	}

	batch := halogentest.QueuedRun(t, fake, "website/settings")
	for _, job := range batch.Jobs {
		client.Attempt(job.(queue.Job)).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "website/settings")).AssertSucceeded()
	for _, post := range []models.Post{posts[0], posts[len(posts)-1]} {
		halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", post.ID, func(e halogen.StoredActivity[models.User]) bool {
			return e.Event == "reindexed" && e.Tenant == fmt.Sprint(forge.ID)
		})
	}
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "posts", elsewhere.ID)
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleEditor), func(n schema.Notification) bool {
		return n.Title == fmt.Sprintf("Chỉ mục tìm kiếm có %d bài viết của ấn phẩm", len(posts)) && n.Status == schema.StatusSuccess
	})
}

// The form's state has the contact address from.
func sendTestEmail(t *testing.T, browser *webtest.Client, from string) *webtest.Response {
	t.Helper()
	response := browser.PostJSON("/admin/forge/website/settings/form-actions/send-test-email", map[string]any{
		"state": map[string]any{"site_name": "The Forge", "contact_email": from},
	})
	if response.Status == http.StatusOK {
		if err := halogentest.Validate("schema.schema.json#/$defs/FormActionResult", []byte(response.Body)); err != nil {
			t.Fatalf("the action's result: %v", err)
		}
	}

	return response
}

func TestATestEmailGoesOutFromTheContactAddressBeforeItIsSaved(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	emails := mailtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	user, err := model.Query[models.User]().WhereEq("role", models.RoleEditor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	sendTestEmail(t, editor, "not an address").AssertUnprocessable().
		AssertJSONPath("errors.contact_email", []string{"Trường địa chỉ liên hệ phải là địa chỉ email hợp lệ."})
	emails.AssertNothingSent()

	sendTestEmail(t, editor, "desk@example.com").AssertOK().
		AssertJSONPath("notification.title", "Đã gửi email thử đến "+user.Email).
		AssertJSONPath("notification.status", "success")
	emails.AssertSent(func(_ admin.TestEmail, email *mail.Email) bool {
		return email.HasTo(user.Email) && email.From.Email == "desk@example.com" && email.Subject == "Email thử từ The Forge"
	})
	if address := publication(t, ctx).ContactEmail; address != "newsroom@example.com" {
		t.Errorf("the test stored the contact address %s", address)
	}

	sendTestEmail(t, tests.As(t, client, models.RoleViewer), "desk@example.com").AssertForbidden()
}

func TestAnEditorSendsFiveTestEmailsAnHour(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	client.Freeze()
	editor := tests.As(t, client, models.RoleEditor)

	for range 5 {
		sendTestEmail(t, editor, "desk@example.com").AssertOK()
	}
	sendTestEmail(t, editor, "desk@example.com").AssertStatus(http.StatusTooManyRequests).AssertHeaderPresent("Retry-After")
	emails.AssertSentTimes[admin.TestEmail](5)
	// The toast waits in the session for the page that the editor stays on.
	editor.Get("/admin/forge/website/settings").
		AssertFlash("toasts.0.title", "Năm email thử mỗi giờ").
		AssertFlash("toasts.0.body", "Gửi email tiếp theo sau 12 phút").
		AssertFlash("toasts.0.status", "warning")

	// The hour gives the attempts back one by one, every twelve minutes.
	client.Travel(12 * time.Minute)
	sendTestEmail(t, editor, "desk@example.com").AssertOK()
}

func sidebarHas(panel schema.Panel, label string) bool {
	for _, group := range panel.Navigation {
		for _, item := range group.Items {
			if item.Label == label {
				return true
			}
		}
	}

	return false
}
