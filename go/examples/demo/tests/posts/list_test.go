package posts

import (
	"context"
	"fmt"
	"maps"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestTheStageFilterKeepsThePostsOfTheChosenStages(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	list := editor.Get("/admin/forge/posts").AssertOK()
	halogentest.AssertTableColumnExists(t, list, "title")
	halogentest.AssertTableFilterExists(t, list, "stage")
	halogentest.AssertCountTableRecords(t, list, 60)

	drafts := editor.Get("/admin/forge/posts?filter[stage]=draft").AssertOK()
	halogentest.AssertCountTableRecords(t, drafts, 8)
	halogentest.AssertCanSeeTableRecords(t, drafts, 58, 2)
	halogentest.AssertCanNotSeeTableRecords(t, drafts, 55, 59)

	pitches := editor.Get("/admin/forge/posts?filter[stage][]=draft&filter[stage][]=pitch&per_page=25").AssertOK()
	halogentest.AssertCountTableRecords(t, pitches, 15)
	halogentest.AssertCanSeeTableRecords(t, pitches, 58, 2)
}

// zephyr writes a post in The Forge under title, which a search for zephyr
// finds among the seed's, published at published, or a draft when nil.
func zephyr(t *testing.T, ctx context.Context, title string, published *time.Time) {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	writer, err := model.Query[models.User]().WhereEq("role", "editor").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := models.Post{PublicationID: forge.ID, UserID: writer.ID, Title: title, Slug: models.Slug(title), Stage: models.StageDraft}
	if published != nil {
		post.Stage, post.Published, post.PublishedAt = models.StageReady, true, published
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
}

func TestDraftsWithoutAPublicationDateComeLastEitherWay(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	now := time.Now()
	zephyr(t, ctx, "Zephyr older", new(now.Add(-48*time.Hour)))
	zephyr(t, ctx, "Zephyr newer", new(now.Add(-time.Hour)))
	zephyr(t, ctx, "Zephyr draft", nil)
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	for sort, titles := range map[string][]string{
		"published_at":  {"Zephyr older", "Zephyr newer", "Zephyr draft"},
		"-published_at": {"Zephyr newer", "Zephyr older", "Zephyr draft"},
	} {
		list := editor.Get("/admin/forge/posts?search=zephyr&sort=" + sort).AssertOK()
		for i, title := range titles {
			list.AssertProp("records.data."+strconv.Itoa(i)+".title", title)
		}
	}
}

func TestTitlesSortAlphabeticallyWhateverTheirCase(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	for _, title := range []string{"banana bread, zephyr", "Apple pie, zephyr", "Cherry tart, zephyr", "apricot jam, zephyr"} {
		zephyr(t, ctx, title, nil)
	}
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	for sort, titles := range map[string][]string{
		"title":  {"Apple pie, zephyr", "apricot jam, zephyr", "banana bread, zephyr", "Cherry tart, zephyr"},
		"-title": {"Cherry tart, zephyr", "banana bread, zephyr", "apricot jam, zephyr", "Apple pie, zephyr"},
	} {
		list := editor.Get("/admin/forge/posts?search=zephyr&sort=" + sort).AssertOK()
		for i, title := range titles {
			list.AssertProp("records.data."+strconv.Itoa(i)+".title", title)
		}
	}
}

func TestAuthorsSortAlphabeticallyWhateverTheirCase(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	for i, name := range []string{"bao Zephyr", "Anh Zephyr", "duc Zephyr", "Chau Zephyr"} {
		author := models.User{Name: name, Email: "zephyr" + strconv.Itoa(i) + "@example.test", Password: "unused", Role: models.RoleAuthor, Locale: "en"}
		if err := model.Create(ctx, &author); err != nil {
			t.Fatal(err)
		}
		title := "Zephyr by " + name
		post := models.Post{PublicationID: forge.ID, UserID: author.ID, Title: title, Slug: models.Slug(title), Stage: models.StageDraft}
		if err := model.Create(ctx, &post); err != nil {
			t.Fatal(err)
		}
	}
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	for sort, authors := range map[string][]string{
		"user__name":  {"Anh Zephyr", "bao Zephyr", "Chau Zephyr", "duc Zephyr"},
		"-user__name": {"duc Zephyr", "Chau Zephyr", "bao Zephyr", "Anh Zephyr"},
	} {
		list := editor.Get("/admin/forge/posts?search=zephyr&sort=" + sort).AssertOK()
		for i, author := range authors {
			list.AssertProp("records.data."+strconv.Itoa(i)+".user__name", author)
		}
	}
}

func TestTheAuthorFilterOffersTheWritersAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	writers, err := model.Query[models.User]().WhereIn("role", []models.Role{models.RoleAuthor, models.RoleContributor}).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	want := map[string]string{}
	for _, writer := range writers {
		want[strconv.FormatInt(writer.ID, 10)] = writer.Name
		if writer.Role == models.RoleContributor {
			want[strconv.FormatInt(writer.ID, 10)] = writer.Name + " (freelance)"
		}
	}

	// Only writers sign posts, and the freelancers among them are marked.
	options := editor.GetJSON("/admin/forge/posts/filters/user/options").AssertOK().JSON[[]map[string]any]()
	got := map[string]string{}
	for _, option := range options {
		got[fmt.Sprint(option["value"])] = fmt.Sprint(option["label"])
	}
	if !maps.Equal(got, want) {
		t.Fatalf("expected the author filter to offer %v, but it offers %v", want, got)
	}
}
