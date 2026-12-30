package posts

import (
	"context"
	"strconv"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// A cell's write sends the version that the list carries in the post's row.
func rowVersion(t *testing.T, browser *webtest.Client, post models.Post) *schema.RecordVersion {
	t.Helper()
	// InnoDB's full-text index cannot find the draft until the transaction commits.
	list := browser.Get("/admin/forge/posts?sort=-id").AssertOK()

	return halogentest.TableRecordVersion(t, list, post.ID)
}

func draftBy(t *testing.T, ctx context.Context, browser *webtest.Client, title string) models.Post {
	t.Helper()
	browser.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": title}).AssertFound()

	return stored(t, ctx, title)
}

func recordOf(post models.Post) string {
	return "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
}

func TestAnAdminPinsAPostToTheHomePageFromItsRow(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin)
	writer := tests.As(t, client, models.RoleAuthor)
	post := draftBy(t, ctx, writer, "Rust 2027")

	list := admin.Get("/admin/forge/posts")
	for _, column := range []string{"featured", "comments_enabled", "reading_time"} {
		halogentest.ReadList(t, list).AssertTableColumnExists(column)
	}
	page := halogentest.UpdateColumn(admin.From("/admin/forge/posts"), recordOf(post), "featured", true, rowVersion(t, admin, post))
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Post saved")
	if !client.Find[models.Post](post.ID).Featured {
		t.Error("the admin's cell didn't pin the post")
	}

	// The writer's table has no Featured column, as the form has no field
	// for them.
	halogentest.UpdateColumn(writer.WithoutRedirects(), recordOf(post), "featured", false, nil).AssertNotFound()
	if !client.Find[models.Post](post.ID).Featured {
		t.Error("the writer's cell unpinned the post")
	}
}

func TestAnEditorChoosesOnlySectionsOfTheTitle(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	list := editor.Get("/admin/forge/posts?sort=id").AssertOK()
	halogentest.ReadList(t, list).AssertCellLabel(1, "category_id", "News")
	log.take()
	list.ReloadOnly("records").AssertOK()
	readsOfSections := 0
	for _, query := range log.take() {
		if reads(query, "categories") {
			readsOfSections++
		}
	}
	// Once for their names and once for their colors.
	if readsOfSections != 2 {
		t.Errorf("read sections %d times for one page", readsOfSections)
	}
	section, err := model.Query[models.Category]().WhereEq("name", "Databases").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	foreign, err := model.Query[models.Category]().WhereEq("name", "Firmware").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	halogentest.UpdateColumn(editor.WithoutRedirects(), "/admin/forge/posts/1", "category_id", foreign.ID, nil).AssertUnprocessable().AssertInvalid("category_id")
	halogentest.UpdateColumn(editor.From("/admin/forge/posts").WithoutRedirects(), "/admin/forge/posts/9", "category_id", section.ID, halogentest.TableRecordVersion(t, list, 9)).AssertFound()
	halogentest.ReadList(t, editor.Get("/admin/forge/posts?sort=id").AssertOK()).AssertCellLabel(9, "category_id", "Databases")
}

func TestACategoryCopyKeepsTheWritersScopeAndRejectsAnOversizedSelection(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := tests.As(t, client, models.RoleAuthor)
	target := draftBy(t, ctx, writer, "Part two")
	other := draftBy(t, ctx, tests.As(t, client, models.RoleContributor), "Part three")
	run := func(posts []int64) *webtest.Response {
		return halogentest.CallAction(writer.WithoutRedirects(), "/admin/forge/posts/1", "copy-category-to-selected", map[string]any{"posts": posts})
	}
	run(make([]int64, 1001)).AssertUnprocessable()
	run([]int64{target.ID, other.ID}).AssertFound()
	got := client.Find[models.Post](target.ID)
	if got.CategoryID == nil || *got.CategoryID != *client.Find[models.Post](1).CategoryID || client.Find[models.Post](other.ID).CategoryID != nil {
		t.Error("the copy did not keep to the writer's posts")
	}
}
