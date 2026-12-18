package events

import (
	"os"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	spatie "github.com/spatie/laravel-tags-go"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The Tags plugin, the module github.com/halogenhq/halogen-tags/go: a
// meetup's topics are Spatie's tags of the type topic, one set that both
// titles share, which the editors name and keep on the Topics page and among
// which the community team chooses. The module's own tests cover the field,
// the filter and the page in depth.

func TestTheTagsPluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, admin.Panel(), "tags", os.DirFS(t.TempDir()))
}

func TestTheEditorsKeepTheTopicsOnTheirPage(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	rust, err := spatie.From(ctx).Find(ctx, "Rust", spatie.Selection{Type: new("topic")})
	if err != nil {
		t.Fatal(err)
	}
	// The seed's topics in the editors' order, Rust first, which four
	// meetups carry, a count that the table asks for once it shows.
	page := tests.As(t, client, models.RoleEditor).Get("/admin/forge/topics").AssertOK()
	halogentest.ReadList(t, page).AssertCountTableRecords(10)
	page.AssertProp("records.data.0.name", "Rust").
		ReloadOnly("lazyStates").AssertProp("lazyStates."+strconv.FormatInt(rust.ID, 10)+".records", float64(4))
	for _, role := range []models.Role{models.RoleModerator, models.RoleAuthor, models.RoleViewer} {
		tests.As(t, client, role).Get("/admin/forge/topics").AssertForbidden()
	}
}

func TestTheCommunityTeamChoosesAmongTheTopicsAndAnEditorNamesOne(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	rust, err := spatie.From(ctx).Find(ctx, "Rust", spatie.Selection{Type: new("topic")})
	if err != nil {
		t.Fatal(err)
	}
	meetup := models.Meetup{
		Title: "Rust Hanoi", Kind: models.MeetupKindTalk, Level: models.LevelOpen, StartsAt: time.Now().AddDate(0, 0, 7),
		Hashtags: db.NewJSON([]string{}), Languages: db.NewJSON([]string{"en"}), Audiences: db.NewJSON([]models.Audience{}),
		Slides: db.NewJSON([]string{}), SlideNames: db.NewJSON(map[string]string{}), Speakers: db.NewJSON([]models.Speaker{}),
	}
	if err := model.Create(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	url := "/admin/forge/meetups/" + strconv.FormatInt(meetup.ID, 10)
	moderator := tests.As(t, client, models.RoleModerator).WithoutRedirects()

	moderator.PatchJSON(url, input("Rust Hanoi", map[string]any{"topics": []map[string]any{{"id": rust.ID, "name": "Rust"}}})).
		AssertFound()
	moderator.PatchJSON(url, input("Rust Hanoi", map[string]any{"topics": []map[string]any{{"name": "Tokio"}}})).
		AssertInvalid("topics.0")
	tagged, err := spatie.For(ctx, &meetup)
	if err != nil {
		t.Fatal(err)
	}
	if held, err := tagged.Query(spatie.Selection{Type: new("topic")}).Get(ctx); err != nil || len(held) != 1 || held[0].ID != rust.ID {
		t.Errorf("the moderator's meetup carries %+v: %v", held, err)
	}

	tests.As(t, client, models.RoleEditor).WithoutRedirects().
		PatchJSON(url, input("Rust Hanoi", map[string]any{"topics": []map[string]any{{"id": rust.ID, "name": "Rust"}, {"name": "Tokio"}}})).
		AssertFound()
	// In the editor's language, Vietnamese.
	if held, err := tagged.Query(spatie.Selection{Type: new("topic")}).Get(ctx); err != nil || len(held) != 2 || held[1].Name.V["vi"] != "Tokio" {
		t.Errorf("the editor's meetup carries %+v: %v", held, err)
	}
}

func TestTheMeetupsListKeepsThoseOfATopic(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	zig, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Zig", "vi": "Zig"}, new("topic"))
	if err != nil {
		t.Fatal(err)
	}
	meetup := models.Meetup{
		Title: "Zig Hanoi", Kind: models.MeetupKindTalk, Level: models.LevelOpen, StartsAt: time.Now().AddDate(0, 0, 7),
		Hashtags: db.NewJSON([]string{}), Languages: db.NewJSON([]string{"en"}), Audiences: db.NewJSON([]models.Audience{}),
		Slides: db.NewJSON([]string{}), SlideNames: db.NewJSON(map[string]string{}), Speakers: db.NewJSON([]models.Speaker{}),
	}
	if err := model.Create(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	if err := spatie.Attach(ctx, &meetup, []spatie.Ref{{ID: zig.ID}}, spatie.Selection{Type: new("topic")}); err != nil {
		t.Fatal(err)
	}

	list := tests.As(t, client, models.RoleModerator).
		Get("/admin/forge/meetups?filter[topics][]=" + strconv.FormatInt(zig.ID, 10)).AssertOK()
	halogentest.ReadList(t, list).AssertCountTableRecords(1).AssertCanSeeTableRecords(meetup.ID)
	list.ReloadOnly("lazyStates").AssertProp("lazyStates."+strconv.FormatInt(meetup.ID, 10)+".topic_names", []any{"Zig"})
}
