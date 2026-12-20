package posts

import (
	"reflect"
	"strconv"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAPartnerPicksTheColumnsOfTheirFileWithTheOriginalURLAndTags(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	syndicated, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereNotNull("canonical_url").With("tags").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	tags := ""
	for i, tag := range syndicated.Tags {
		if i > 0 {
			tags += "; "
		}
		tags += tag.Name
	}

	// The file keeps the list's order of its columns, whatever order the
	// partner checked them in, and the export's own columns after the
	// table's.
	rows := halogentest.ExportRows(t, editor, "/admin/forge/posts", halogentest.ExportChoice{
		Columns: []string{"tags__name", "canonical_url", "title"},
		Keys:    []string{strconv.FormatInt(syndicated.ID, 10)},
	})
	if want := [][]string{{"Tiêu đề", "URL gốc", "Thẻ"}, {syndicated.Title, *syndicated.CanonicalURL, tags}}; !reflect.DeepEqual(rows, want) {
		t.Errorf("the file holds %q, want %q", rows, want)
	}
}

func TestAPartnersFeedImportedTwiceUpdatesItsArticlesRatherThanFilingThemAgain(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)

	// The partner's sheet is separated by semicolons, dates its licences
	// day first, and names a section that the magazine lacks.
	feed := "Title;Original URL;Excerpt;Category;Licence ends\r\n" +
		"Async traits land;https://partner.example/async-traits;What changes for libraries;Gardening;31/12/2026\r\n"
	for range 2 {
		halogentest.Import(editor.From("/admin/forge/posts"), "/admin/forge/posts", "feed.csv", []byte(feed), nil).
			AssertRedirect("/admin/forge/posts").
			// The editor reads the panel in Vietnamese.
			AssertFlash("toasts.0.title", "Đã bắt đầu nhập")
	}

	imported, err := model.Query[models.Post]().WhereEq("canonical_url", "https://partner.example/async-traits").With("category").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if len(imported) != 1 {
		t.Fatalf("the feed filed %d articles", len(imported))
	}
	article := imported[0]
	if article.Title != "Async traits land" || article.Category == nil || article.Category.Name != "News" ||
		article.ExpiresOn == nil || article.ExpiresOn.String() != "2026-12-31" {
		t.Errorf("the article is filed as %+v, under %+v", article, article.Category)
	}

	// A viewer, who writes no post, files none from a feed.
	tests.As(t, client, models.RoleViewer).Get("/admin/forge/posts/imports/example").AssertForbidden()
}

// Nested loops alone are the plan that statistics counting no post lead
// PostgreSQL to, which would run the search's union again for each post of the
// list: ten thousand times over ten thousand rows. The search finds the posts
// through the index and through their writer's name, more of them than it
// matches beside the index.
func TestASearchReadsThePostsItFindsOnceWhateverPostgreSQLPlans(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if db.From(ctx).Dialect() != db.Postgres {
		t.Skip("the plans are PostgreSQL's")
	}
	forge := tests.Forge(t, ctx)
	writer := tests.Hire(t, ctx, models.RoleAuthor, "wes.zyzzyva@forge.test")
	if _, err := db.Exec(ctx, "update users set name = 'Wes Zyzzyva' where id = ?", writer.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := db.Exec(ctx, "insert into posts (publication_id, user_id, title, slug, stage, created_at, updated_at) "+
		"select ?, ?, 'Draft ' || n, 'draft-' || n, 'draft', now(), now() from generate_series(1, 9998) n", forge.ID, writer.ID); err != nil {
		t.Fatal(err)
	}
	for _, title := range []string{"Zyzzyva release notes", "Zyzzyva pitch"} {
		post := models.Post{PublicationID: forge.ID, UserID: writer.ID, Title: title, Slug: models.Slug(title), Stage: models.StageDraft}
		if err := model.Create(ctx, &post); err != nil {
			t.Fatal(err)
		}
	}
	// A search that ran its union for each post fails at the timeout rather
	// than holding the run.
	for _, setting := range []string{"set local enable_hashjoin = off", "set local enable_mergejoin = off", "set local statement_timeout = '10s'"} {
		if _, err := db.Exec(ctx, setting); err != nil {
			t.Fatal(err)
		}
	}
	editor := tests.As(t, client, models.RoleEditor)

	halogentest.ReadList(t, editor.Get("/admin/forge/posts?search=zyzzyva").AssertOK()).AssertCountTableRecords(10_000)
	rows := halogentest.ExportRows(t, editor, "/admin/forge/posts", halogentest.ExportChoice{Query: "search=zyzzyva", Columns: []string{"title"}})
	if len(rows) != 10_001 {
		t.Errorf("the file holds %d rows, want its header and the ten thousand posts", len(rows))
	}
}
