package panel

import (
	"net/url"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestOnlyTheEditorsSaveTheSettingsThatTheirReadersSee(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	settings := map[string]any{
		"site_name": "The Forge Weekly", "tagline": nil, "contact_email": "newsroom@example.com",
		"comments_enabled_by_default": false, "structured_data": nil,
	}

	viewer := actAs(client.Client.NewBrowser(), "viewer")
	page := viewer.Get("/admin/forge/settings").AssertOK().Prop[schema.Page]("page")
	if *page.HasSubmit || page.SubmitDenial == nil || *page.SubmitDenial != "Only editors change the settings." {
		t.Fatalf("a viewer's settings page submits %v, under %v", *page.HasSubmit, page.SubmitDenial)
	}
	viewer.PatchJSON("/admin/forge/settings", settings).AssertForbidden()
	if !sidebarHas(viewer.Get("/admin/forge").AssertOK().Prop[schema.Panel]("panel"), "Settings") {
		t.Error("the sidebar hides the settings from a viewer, who reads them")
	}

	moderator := actAs(client.Client.NewBrowser(), "moderator")
	moderator.Get("/admin/forge/settings").AssertForbidden()
	if sidebarHas(moderator.Get("/admin/forge").AssertOK().Prop[schema.Panel]("panel"), "Settings") {
		t.Error("the sidebar shows the settings to a moderator, who may not open them")
	}

	editor := actAs(client.Client.NewBrowser(), "editor")
	editor.WithoutRedirects().PatchJSON("/admin/forge/settings", settings).AssertRedirect("/admin/forge/settings")
	setting, err := model.Query[models.Setting]().OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if setting.SiteName != "The Forge Weekly" || setting.Tagline != nil || *setting.CommentsEnabledByDefault {
		t.Errorf("the save stored %+v", setting)
	}
	editor.PatchJSON("/admin/forge/settings", map[string]any{"site_name": "", "contact_email": "newsroom"}).AssertUnprocessable()
}

func TestAPortraitUploadsForTheProfileAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")
	upload := func(page, field string) *webtest.Response {
		return author.WithHeader("Accept", "application/json").
			Upload("/admin/forge/uploads", url.Values{"page": {page}, "field": {field}}, webtest.FakeImage("file", "portrait.png", 400, 400))
	}

	upload("settings", "site_name").AssertForbidden()
	upload("profile", "bio").AssertNotFound()
	token := upload("profile", "avatar").AssertOK().JSON[map[string]string]()["token"]

	author.WithHeader("Referer", "/admin/forge/profile").PatchJSON("/admin/forge/profile", map[string]any{
		"name": "An Pham", "avatar": token, "bio": nil, "locale": "en",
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

// sidebarHas reports whether panel's sidebar has an item labelled label.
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
