package tenancy

import (
	"net/url"
	"strings"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// A title's profile, which its admins keep: the logo uploads for the
// profile's page, waits for the save, and becomes the title's once the
// profile saves, on the public disk.

func TestAnAdminGivesTheTitleItsLogo(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := title(t, ctx, "forge")
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")

	uploaded := admin.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"page": {"publication"}, "field": {"logo"}}, webtest.FakeImage("file", "forge.png", 256, 256)).
		AssertOK()
	token := uploaded.JSON[struct {
		Token string `json:"token"`
	}]().Token
	if token == "" {
		t.Fatalf("the upload answered %s", uploaded.Body)
	}

	admin.From("/admin/forge/publication").WithoutRedirects().
		PatchJSON("/admin/forge/publication", map[string]any{"name": forge.Name, "logo": token}).
		AssertRedirect("/admin/forge/publication")
	saved, err := model.Find[models.Publication](ctx, forge.ID)
	if err != nil || saved.Logo == nil || !strings.HasPrefix(*saved.Logo, "publications/") {
		t.Fatalf("the title's logo is %v, %v", saved.Logo, err)
	}

	// The tenant menu shows the new logo.
	admin.Get("/admin/forge").AssertOK().AssertProp("panel.tenant.avatarUrl", "/storage/"+*saved.Logo)
}

func TestAnEditorUploadsNoLogo(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	editor.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"page": {"publication"}, "field": {"logo"}}, webtest.FakeImage("file", "forge.png", 256, 256)).
		AssertForbidden()
	editor.Get("/admin/forge").AssertOK().AssertPropMissing("panel.tenant.menu.profile")
}
