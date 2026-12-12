package posts

import (
	"reflect"
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAPartnerPicksTheColumnsOfTheirFileWithTheOriginalURLAndTags(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := actAs(client.Client.NewBrowser(), "editor")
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
	if want := [][]string{{"Title", "Original URL", "Tags"}, {syndicated.Title, *syndicated.CanonicalURL, tags}}; !reflect.DeepEqual(rows, want) {
		t.Errorf("the file holds %q, want %q", rows, want)
	}
}

func TestAPartnersFeedImportedTwiceUpdatesItsArticlesRatherThanFilingThemAgain(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := actAs(client.Client.NewBrowser(), "editor")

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
	actAs(client.Client.NewBrowser(), "viewer").Get("/admin/forge/posts/imports/example").AssertForbidden()
}
