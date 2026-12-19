package events

import (
	"net/url"
	"os"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	spatie "github.com/spatie/laravel-medialibrary-go"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The Media library plugin, the module
// github.com/halogenhq/halogen-media-library/go: a meetup's photos are
// Spatie's media of the collection photos, which the community team adds on
// the meetup, and which the editors keep on the Photos page of the Events
// desk, across both titles. The module's own tests cover the field, the
// thumbnails and the page in depth.

func TestTheMediaLibraryPluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, admin.Panel(), "media-library", os.DirFS(t.TempDir()))
}

func TestTheCommunityTeamAddsAMeetupsPhotosWhichItsPageAndTheListShow(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator).WithoutRedirects()
	rust := night(t, client, "Rust Hanoi", map[string]string{})
	page := "/admin/forge/meetups/" + itoa(rust.ID)

	crowd := token(moderator.WithHeader("Accept", "application/json").Upload("/admin/forge/uploads?"+url.Values{
		"resource": {"meetups"},
		"record":   {itoa(rust.ID)},
		"field":    {"photos"},
	}.Encode(), nil, webtest.FakeImage("file", "crowd.png", 64, 48)))
	moderator.PatchJSON(page, input("Rust Hanoi", map[string]any{"photos": []map[string]any{{"upload": crowd, "name": "The crowd"}}})).
		AssertFound()

	moderator.Get(page).AssertOK().AssertProp("record.photos.0.name", "The crowd")
	moderator.Get("/admin/forge/meetups").AssertOK().
		ReloadOnly("lazyStates").AssertProp("lazyStates."+itoa(rust.ID)+".thumbnails.0.name", "The crowd")
}

func TestTheEditorsKeepThePhotosPageWhichTheCommunityTeamReads(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// The seed's photos of the first two meetups.
	for _, role := range []models.Role{models.RoleEditor, models.RoleModerator} {
		list := tests.As(t, client, role).Get("/admin/forge/media-library").AssertOK()
		halogentest.ReadList(t, list).AssertCountTableRecords(3)
	}
	for _, role := range []models.Role{models.RoleAuthor, models.RoleContributor, models.RoleViewer} {
		tests.As(t, client, role).Get("/admin/forge/media-library").AssertForbidden()
	}

	stage := "/admin/forge/media-library/1"
	rename := map[string]any{"name": "Lan Phan on the stage"}
	halogentest.CallAction(tests.As(t, client, models.RoleModerator).WithoutRedirects(), stage, "rename-media", rename).
		AssertForbidden()
	halogentest.CallAction(tests.As(t, client, models.RoleEditor).WithoutRedirects(), stage, "rename-media", rename)
	renamed, err := spatie.From(ctx).Find(ctx, 1)
	if err != nil || renamed.Name != "Lan Phan on the stage" {
		t.Errorf("the stage is %+v: %v", renamed, err)
	}
}

func TestAMeetupsPhotosStayWithItWhenItsDuplicatedAsNextMonths(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// The seed's first meetup, with its two photos.
	march := client.Find[models.Meetup](1)
	moderator := tests.As(t, client, models.RoleModerator).WithoutRedirects()

	halogentest.CallAction(moderator, "/admin/forge/meetups/1", "replicate", nil).AssertFound()
	april, err := model.Query[models.Meetup]().WhereEq("title", march.Title).Where("id", "!=", march.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	photos := func(meetup *models.Meetup) []spatie.Media {
		t.Helper()
		owner, err := spatie.OwnerOf(meetup)
		if err != nil {
			t.Fatal(err)
		}
		media, err := spatie.From(ctx).GetMedia(ctx, owner, "photos")
		if err != nil {
			t.Fatal(err)
		}
		return media
	}
	if kept, taken := photos(&march), photos(&april); len(kept) != 2 || len(taken) != 0 {
		t.Errorf("the first meetup keeps %d photos, and next month's takes %d", len(kept), len(taken))
	}
}
