package posts

import (
	"context"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// written stores a draft of author's in The Forge, in stage, which an editor then edits.
func written(t *testing.T, ctx context.Context, author *models.User, title string, stage models.Stage) models.Post {
	t.Helper()
	post := models.Post{
		PublicationID: tests.Forge(t, ctx).ID, UserID: author.ID, Title: title, Slug: models.Slug(title), Excerpt: new("What the year brought."), Stage: stage,
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return post
}

// timelineEntry returns the entry of id on the post's timeline as reader reads it.
func timelineEntry(t *testing.T, reader *webtest.Client, path, id string) schema.ActivityEntry {
	t.Helper()
	entries := reader.Get(path).AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
	at := slices.IndexFunc(entries, func(e schema.ActivityEntry) bool { return e.ID == id })
	if at < 0 {
		t.Fatalf("the timeline of %s has no entry %s", path, id)
	}

	return entries[at]
}

func isRestorable(entry schema.ActivityEntry, field string) bool {
	return slices.ContainsFunc(entry.Changes, func(c schema.ActivityChange) bool { return c.Field == field && c.Restorable != nil && *c.Restorable })
}

func restorePath(entry schema.ActivityEntry) string {
	if entry.RestoreURL == nil {
		return ""
	}

	return strings.TrimPrefix(*entry.RestoreURL, "http://example.com")
}

func TestAnEditorRestoresTheHeadlineAndTeaserThatAnEditSpoiledAndKeepsALaterChange(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := tests.As(t, c, models.RoleEditor)
	post := written(t, ctx, tests.Staff(t, ctx, models.RoleAuthor), "Rust 2027 in review", models.StageDraft)
	path := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": "Rust 2027 in reveiw", "excerpt": "Spoiled"}).AssertFound()
	updated := func(e halogen.StoredActivity[models.User]) bool { return e.Event == "updated" }
	spoiled := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", post.ID, updated)
	editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": "Rust 2027 in reveiw", "comments_enabled": false}).AssertFound()

	entry := timelineEntry(t, editor, path, spoiled.ID)
	if !isRestorable(entry, "title") || !isRestorable(entry, "excerpt") || restorePath(entry) == "" {
		t.Fatalf("the spoiling edit offers no restore: %+v", entry)
	}
	preview := editor.GetJSON(restorePath(entry)).AssertOK().
		AssertJSONPath("changes.0.field", "title").
		AssertJSONPath("changes.0.old", "Rust 2027 in reveiw").
		AssertJSONPath("changes.0.new", "Rust 2027 in review").
		AssertJSONPath("changes.1.field", "excerpt").
		JSON[schema.ActivityRestorePreview]()
	editor.From(path).WithHeader("If-Match", string(*preview.Version)).PostJSON(restorePath(entry), map[string]any{"fields": []string{"title", "excerpt"}}).
		AssertFlash("toasts.0.status", "success")

	restored := c.Find[models.Post](post.ID)
	if restored.Title != "Rust 2027 in review" || restored.Excerpt == nil || *restored.Excerpt != "What the year brought." ||
		restored.CommentsEnabled == nil || *restored.CommentsEnabled {
		t.Errorf("the restore left %q, %v and comments %v", restored.Title, restored.Excerpt, restored.CommentsEnabled)
	}
	restore := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", post.ID, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "values_restored"
	})
	if restore.RestoredFrom != spoiled.ID || len(restore.Changes) != 2 {
		t.Errorf("the restore's entry is %+v", restore.Activity)
	}
	shown := timelineEntry(t, editor, path, restore.ID)
	if shown.Kind != schema.ActivityKindUpdated || shown.RestoredFrom == nil || shown.RestoredFrom.ID != spoiled.ID || shown.RestoredFrom.CreatedAt == "" {
		t.Errorf("the timeline shows the restore as %+v", shown)
	}

	// The record holds the values already.
	editor.From(path).WithHeader("If-Match", "*").PostJSON(restorePath(entry), map[string]any{"fields": []string{"title"}}).AssertFlash("toasts.0.status", "info")
}

func TestARestoreRefusesWhatTheLogKeptNoValueOfAndWhatTheReaderMayNotChange(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	author := tests.Staff(t, ctx, models.RoleAuthor)
	post := written(t, ctx, author, "Reviewed twice", models.StageInReview)
	path := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	editor := tests.As(t, c, models.RoleEditor)
	first, second := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleAdmin)
	editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": post.Title, "reviewer_id": first.ID}).AssertFound()
	key := tagKeys(t, ctx)
	editor.WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": "Reviewed thrice", "reviewer_id": second.ID, "tags": []string{key["Rust"]}}).AssertFound()
	changed := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", post.ID, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "updated" && slices.ContainsFunc(e.Changes, func(f halogen.FieldChange) bool { return f.Field == "tags" })
	})

	entry := timelineEntry(t, editor, path, changed.ID)
	if !isRestorable(entry, "title") || !isRestorable(entry, "reviewer_id") || isRestorable(entry, "tags") {
		t.Fatalf("the editor may restore %+v", entry.Changes)
	}
	restore := restorePath(entry)
	editor.GetJSON(restore + "?field=tags").AssertUnprocessable().AssertInvalid("tags")
	editor.GetJSON(restore + "?field=content").AssertUnprocessable().AssertInvalid("content")
	editor.GetJSON(restore + "?field=nonsense").AssertUnprocessable().AssertInvalid("nonsense")
	editor.From(path).WithHeader("If-Match", "*").PostJSON(restore, map[string]any{"fields": []string{}}).AssertUnprocessable().AssertInvalid("fields")

	// The writer sees the reviewer that the editor chose, and may not choose another.
	writer := tests.As(t, c, models.RoleAuthor)
	mine := timelineEntry(t, writer, path, changed.ID)
	if !isRestorable(mine, "title") || isRestorable(mine, "reviewer_id") {
		t.Fatalf("the writer may restore %+v", mine.Changes)
	}
	writer.GetJSON(restore + "?field=reviewer_id").AssertUnprocessable().AssertInvalid("reviewer_id")
	writer.From(path).WithHeader("If-Match", "*").PostJSON(restore, map[string]any{"fields": []string{"reviewer_id"}}).AssertUnprocessable().AssertInvalid("reviewer_id")
	if kept := c.Find[models.Post](post.ID); kept.ReviewerID == nil || *kept.ReviewerID != second.ID {
		t.Errorf("the writer's refused restore left the reviewer %v", kept.ReviewerID)
	}

	// A moderator changes no post.
	tests.As(t, c, models.RoleModerator).GetJSON(restore).AssertForbidden()
	tests.As(t, c, models.RoleModerator).PostJSON(restore, map[string]any{"fields": []string{"title"}}).AssertForbidden()
}

func TestARestoreThatASaveOvertookWritesNothing(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	post := written(t, ctx, tests.Staff(t, ctx, models.RoleAuthor), "Async closures", models.StageDraft)
	path := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	editor, chief := tests.As(t, c, models.RoleEditor), tests.As(t, c, models.RoleAdmin)
	editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": "Async closurse"}).AssertFound()
	spoiled := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", post.ID, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "updated"
	})
	restore := restorePath(timelineEntry(t, editor, path, spoiled.ID))
	preview := editor.GetJSON(restore + "?field=title").AssertOK().JSON[schema.ActivityRestorePreview]()

	chief.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": "Async closures, stabilized"}).AssertFound()
	editor.From(path).WithHeader("If-Match", string(*preview.Version)).PostJSON(restore, map[string]any{"fields": []string{"title"}}).
		AssertFlash("toasts.0.status", "danger")
	if kept := c.Find[models.Post](post.ID); kept.Title != "Async closures, stabilized" {
		t.Errorf("the stale restore wrote %q", kept.Title)
	}
	restores, err := admin.Activity.List(ctx, halogen.ActivityQuery{
		Panel: "/admin", Resources: []string{"posts"}, RecordKey: strconv.FormatInt(post.ID, 10), Events: []string{"values_restored"}, Limit: 10,
	})
	if err != nil || len(restores) > 0 {
		t.Errorf("the stale restore logged %+v (%v)", restores, err)
	}
}
