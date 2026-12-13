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

// rowVersion returns post's version as browser's list carries it in the
// post's row, which a cell's write sends.
func rowVersion(t *testing.T, browser *webtest.Client, post models.Post) *schema.RecordVersion {
	t.Helper()
	// InnoDB's full-text index cannot find the draft until the transaction commits.
	list := browser.Get("/admin/forge/posts?sort=-id").AssertOK()

	return halogentest.TableRecordVersion(t, list, post.ID)
}

// draftBy returns a draft titled title that browser's member writes.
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
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	admin := as(client.Client.NewBrowser(), "admin")
	writer := as(client.Client.NewBrowser(), "author")
	post := draftBy(t, ctx, writer, "Rust 2027")

	list := admin.Get("/admin/forge/posts")
	for _, column := range []string{"featured", "comments_enabled", "reading_time"} {
		halogentest.AssertTableColumnExists(t, list, column)
	}
	page := halogentest.UpdateColumn(admin.From("/admin/forge/posts"), recordOf(post), "featured", true, rowVersion(t, admin, post))
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Post saved")
	if !postWithID(t, ctx, post.ID).Featured {
		t.Error("the admin's cell didn't pin the post")
	}

	// The writer's table has no Featured column, as the form has no field
	// for them.
	halogentest.UpdateColumn(writer.WithoutRedirects(), recordOf(post), "featured", false, nil).AssertNotFound()
	if !postWithID(t, ctx, post.ID).Featured {
		t.Error("the writer's cell unpinned the post")
	}
}

func TestAWriterCorrectsTheirPostsReadingTimeInItsRow(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")
	post := draftBy(t, ctx, writer, "Rust 2027")
	colleagues, err := model.Query[models.Post]().WhereEq("publication_id", 1).Where("user_id", "<>", post.UserID).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	page := halogentest.UpdateColumn(writer.From("/admin/forge/posts"), recordOf(post), "reading_time", 12, rowVersion(t, writer, post))
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Post saved")
	if minutes := postWithID(t, ctx, post.ID).ReadingTime; minutes == nil || *minutes != 12 {
		t.Errorf("the post reads in %v minutes, not 12", minutes)
	}

	// The form's rules check the cell's value, and the cell shows their
	// error.
	for _, minutes := range []int{0, 601} {
		halogentest.UpdateColumn(writer.WithoutRedirects(), recordOf(post), "reading_time", minutes, nil).
			AssertUnprocessable().
			AssertInvalid("reading_time")
	}
	// A colleague's post is out of the writer's reach.
	halogentest.UpdateColumn(writer.WithoutRedirects(), recordOf(colleagues), "reading_time", 12, nil).AssertNotFound()

	// A cleared input writes no reading time, which the edit page estimates
	// again.
	halogentest.UpdateColumn(writer.From("/admin/forge/posts").WithoutRedirects(), recordOf(post), "reading_time", nil, nil).AssertFound()
	if minutes := postWithID(t, ctx, post.ID).ReadingTime; minutes != nil {
		t.Errorf("the cleared cell left %d minutes", *minutes)
	}
	if minutes := postWithID(t, ctx, colleagues.ID).ReadingTime; !equalMinutes(minutes, colleagues.ReadingTime) {
		t.Errorf("the colleague's post reads in %v minutes", minutes)
	}
}

func TestClosingCommentsOverANewerSaveWritesNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := as(client.Client.NewBrowser(), "editor")
	admin := as(client.Client.NewBrowser(), "admin")
	post := draftBy(t, ctx, as(client.Client.NewBrowser(), "author"), "Rust 2027")
	version := rowVersion(t, admin, post)

	halogentest.UpdateColumn(editor.From("/admin/forge/posts").WithoutRedirects(), recordOf(post), "comments_enabled", false, version).AssertFound()

	page := halogentest.UpdateColumn(admin.From("/admin/forge/posts"), recordOf(post), "comments_enabled", true, version)
	halogentest.AssertNotified(t, page, schema.StatusDanger, "The post changed since you opened it.")
	if open := postWithID(t, ctx, post.ID).CommentsEnabled; open == nil || *open {
		t.Error("the stale cell opened the comments again")
	}
}

func equalMinutes(a, b *int32) bool {
	return a == nil && b == nil || a != nil && b != nil && *a == *b
}

func TestAnEditorChoosesOnlySectionsOfTheTitle(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	list := editor.Get("/admin/forge/posts?sort=id").AssertOK()
	halogentest.AssertCellLabel(t, list, 1, "category_id", "News")
	log.take()
	list.ReloadOnly("records").AssertOK()
	readsOfSections := 0
	for _, query := range log.take() {
		if reads(query, "categories") {
			readsOfSections++
		}
	}
	if readsOfSections != 1 {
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
	halogentest.AssertCellLabel(t, editor.Get("/admin/forge/posts?sort=id").AssertOK(), 9, "category_id", "Databases")
}

func TestACategoryCopyKeepsTheWritersScopeAndRejectsAnOversizedSelection(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")
	target := draftBy(t, ctx, writer, "Part two")
	other := draftBy(t, ctx, halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "contributor"), "Part three")
	run := func(posts []int64) *webtest.Response {
		return halogentest.CallAction(writer.WithoutRedirects(), "/admin/forge/posts/1", "copy-category-to-selected", map[string]any{"posts": posts})
	}
	run(make([]int64, 1001)).AssertStatus(413)
	run([]int64{target.ID, other.ID}).AssertFound()
	got := postWithID(t, ctx, target.ID)
	if got.CategoryID == nil || *got.CategoryID != *postWithID(t, ctx, 1).CategoryID || postWithID(t, ctx, other.ID).CategoryID != nil {
		t.Error("the copy did not keep to the writer's posts")
	}
}
