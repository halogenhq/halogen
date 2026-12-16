package tenancy

import (
	"context"
	"errors"
	"net/url"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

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
	admin := tests.As(t, client, models.RoleAdmin)

	uploaded := admin.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"page": {"publication"}, "field": {"logo"}}.Encode(), nil, webtest.FakeImage("file", "forge.png", 256, 256)).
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
	saved := client.Find[models.Publication](forge.ID)
	if saved.Logo == nil || !strings.HasPrefix(*saved.Logo, "publications/") {
		t.Fatalf("the title's logo is %v", saved.Logo)
	}

	// The tenant menu shows the new logo.
	admin.Get("/admin/forge").AssertOK().AssertProp("panel.tenant.avatarUrl", "/storage/"+*saved.Logo)
}

func TestAProfileWhoseListenerFailsIsSavedWithItsLogo(t *testing.T) {
	errCacheDown := errors.New("the website's cache is down")
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Listeners = append(options.Listeners, laravel.Listen(func(context.Context, model.Updated[models.Publication]) error {
			return errCacheDown
		}))
	}))
	forge := title(t, client.Context(), "forge")
	admin := tests.As(t, client, models.RoleAdmin)
	token := admin.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"page": {"publication"}, "field": {"logo"}}.Encode(), nil, webtest.FakeImage("file", "forge.png", 256, 256)).
		AssertOK().
		JSON[map[string]string]()["token"]

	page := admin.From("/admin/forge/publication").
		PatchJSON("/admin/forge/publication", map[string]any{"name": "The New Forge", "logo": token}).
		AssertOK().
		AssertReported(errCacheDown)

	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Publication saved.")
	saved := client.Find[models.Publication](forge.ID)
	if saved.Name != "The New Forge" || saved.Logo == nil {
		t.Fatalf("the title is %s with the logo %v", saved.Name, saved.Logo)
	}
	client.Disk("public").AssertExists(*saved.Logo)
}

func TestAnEditorUploadsNoLogo(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)

	editor.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"page": {"publication"}, "field": {"logo"}}.Encode(), nil, webtest.FakeImage("file", "forge.png", 256, 256)).
		AssertForbidden()
	editor.Get("/admin/forge").AssertOK().AssertPropMissing("panel.tenant.menu.profile")
}
