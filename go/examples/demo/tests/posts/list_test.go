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
	editor := tests.As(t, client, models.RoleEditor)

	list := editor.Get("/admin/forge/posts").AssertOK()
	halogentest.ReadList(t, list).
		AssertTableColumnExists("title").
		AssertTableFilterExists("stage").
		AssertCountTableRecords(60)

	drafts := editor.Get("/admin/forge/posts?filter[stage]=draft").AssertOK()
	halogentest.ReadList(t, drafts).
		AssertCountTableRecords(8).
		AssertCanSeeTableRecords(58, 2).
		AssertCanNotSeeTableRecords(55, 59)

	pitches := editor.Get("/admin/forge/posts?filter[stage][]=draft&filter[stage][]=pitch&per_page=25").AssertOK()
	halogentest.ReadList(t, pitches).
		AssertCountTableRecords(15).
		AssertCanSeeTableRecords(58, 2)
}

func postBy(t *testing.T, ctx context.Context, writer *models.User, title string, published *time.Time) {
	t.Helper()
	post := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: writer.ID, Title: title, Slug: models.Slug(title), Stage: models.StageDraft}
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
	writer := tests.Hire(t, client.Context(), models.RoleAuthor, "zephyr@example.test")
	postBy(t, ctx, writer, "Zephyr older", new(now.Add(-48*time.Hour)))
	postBy(t, ctx, writer, "Zephyr newer", new(now.Add(-time.Hour)))
	postBy(t, ctx, writer, "Zephyr draft", nil)
	author := tests.AsUser(client, writer).WithoutRedirects().From("/admin/forge/posts")

	for sort, titles := range map[string][]string{
		"published_at":  {"Zephyr older", "Zephyr newer", "Zephyr draft"},
		"-published_at": {"Zephyr newer", "Zephyr older", "Zephyr draft"},
	} {
		list := author.Get("/admin/forge/posts?sort=" + sort).AssertOK()
		for i, title := range titles {
			list.AssertProp("records.data."+strconv.Itoa(i)+".title", title)
		}
	}
}

func TestTitlesSortAlphabeticallyWhateverTheirCase(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := tests.Hire(t, client.Context(), models.RoleAuthor, "zephyr@example.test")
	for _, title := range []string{"banana bread, zephyr", "Apple pie, zephyr", "Cherry tart, zephyr", "apricot jam, zephyr"} {
		postBy(t, ctx, writer, title, nil)
	}
	author := tests.AsUser(client, writer).WithoutRedirects().From("/admin/forge/posts")

	for sort, titles := range map[string][]string{
		"title":  {"Apple pie, zephyr", "apricot jam, zephyr", "banana bread, zephyr", "Cherry tart, zephyr"},
		"-title": {"Cherry tart, zephyr", "banana bread, zephyr", "apricot jam, zephyr", "Apple pie, zephyr"},
	} {
		list := author.Get("/admin/forge/posts?sort=" + sort).AssertOK()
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
	editor := tests.As(t, client, models.RoleEditor)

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
	editor := tests.As(t, client, models.RoleEditor)
	writers, err := model.Query[models.User]().WhereIn("role", []models.Role{models.RoleAuthor, models.RoleContributor}).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	want := map[string]string{}
	for _, writer := range writers {
		want[strconv.FormatInt(writer.ID, 10)] = writer.Name
		if writer.Role == models.RoleContributor {
			want[strconv.FormatInt(writer.ID, 10)] = writer.Name + " (cộng tác viên)"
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
