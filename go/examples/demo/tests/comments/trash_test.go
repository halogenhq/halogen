// Package comments tests moderation, the sections and tags, and the photo
// desk's Media library of The Forge in Go, and holds fixture resources of
// builders that the magazine places nowhere.
package comments

import (
	"fmt"
	"strings"
	"testing"
	"time"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

const queue = "/admin/forge/comments"

func TestAnApprovalIsUndoneOnceByItsModerator(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	events := eventtest.New(client)
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "approve", nil).AssertFound()
	undo := halogentest.UndoURL(t, admin.Get(queue).AssertOK())
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Resource == "comments" && e.Action == "approve" && len(e.Changes) == 1
	})
	tests.As(t, client, models.RoleEditor).PostJSON(undo, map[string]any{}).AssertNotFound()
	admin.PostJSON(strings.Replace(undo, "/comments/", "/posts/", 1), map[string]any{}).AssertNotFound()
	admin.From(queue).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, admin.Get(queue).AssertOK(), schema.StatusSuccess, "Change undone")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		return e.Resource == "comments" && len(e.Changes) == 1 && e.Changes[0].Field == "status"
	})
	comment := client.Find[models.Comment](1)
	if comment.Status != models.CommentStatusPending {
		t.Fatalf("undo left %s", comment.Status)
	}
	admin.PostJSON(undo, map[string]any{}).AssertNotFound()
}

func TestAnExpiredUndoLeavesTheApprovalInPlace(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "approve", nil).AssertFound()
	undo := halogentest.UndoURL(t, admin.Get(queue).AssertOK())

	client.Travel(10*time.Minute + time.Second)
	admin.PostJSON(undo, map[string]any{}).AssertNotFound()
	if comment := client.Find[models.Comment](1); comment.Status != models.CommentStatusApproved {
		t.Errorf("the expired undo left the comment %s", comment.Status)
	}
}

func TestABulkUndoKeepsALaterDecisionAndClosingForgetsIt(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.CallBulkAction(admin.From(queue).WithoutRedirects(), queue, "approve-selected", []any{"1", "2"}, nil).AssertFound()
	undo := halogentest.UndoURL(t, admin.Get(queue).AssertOK())
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/2", "mark-as-spam", nil).AssertFound()
	admin.From(queue).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, admin.Get(queue).AssertOK(), schema.StatusWarning, "Undone")
	for id, want := range map[int]models.CommentStatus{1: models.CommentStatusPending, 2: models.CommentStatusSpam} {
		c := client.Find[models.Comment](id)
		if c.Status != want {
			t.Errorf("comment %d = %s, want %s", id, c.Status, want)
		}
	}
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "approve", nil).AssertFound()
	undo = halogentest.UndoURL(t, admin.Get(queue).AssertOK())
	admin.DeleteJSON(undo).AssertNoContent()
	admin.PostJSON(undo, map[string]any{}).AssertNotFound()
}

func TestBulkRestoreAndErasureReportWrites(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	events := eventtest.New(client)
	keys := []any{"1", "2"}
	run := func(action string) {
		halogentest.CallBulkAction(admin.From(queue).WithoutRedirects(), queue, action, keys, nil).AssertFound()
	}
	run("delete")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordDeleted) bool { return e.Resource == "comments" && fmt.Sprint(e.Key) == "1" })
	undo := halogentest.UndoURL(t, admin.Get(queue+"?filter[trashed]=0").AssertOK())
	admin.From(queue).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, admin.Get(queue).AssertOK(), schema.StatusSuccess, "Undone")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool { return e.Resource == "comments" && fmt.Sprint(e.Key) == "2" })
	run("delete")
	run("restore")
	for _, key := range keys {
		c := client.Find[models.Comment](key)
		if c.DeletedAt != nil {
			t.Fatalf("comment %s still in trash", key)
		}
	}
	run("delete")
	run("force-delete")
	admin.Get(queue + "/1/edit").AssertNotFound()
	admin.Get(queue + "/2/edit").AssertNotFound()
}

func TestTheTrashKeepsACommentsScreenshotsUntilItIsEmptied(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	public := client.Disk("public")
	keys, screenshots := []any{"1", "2"}, []string{}
	for _, key := range keys {
		token := admin.WithHeader("Accept", "application/json").
			Upload("/admin/forge/uploads?resource=comments&field=body", nil, webtest.FakeImage("file", "panic.png", 64, 48)).
			AssertOK().
			JSON[map[string]string]()["token"]
		comment := client.Find[models.Comment](key)
		admin.From(queue).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(fmt.Sprintf("%s/%v", queue, key), map[string]any{
			"post_id": comment.PostID, "author_name": comment.AuthorName, "author_email": comment.AuthorEmail, "status": comment.Status,
			"body": "It panics here:\n\n![The panic](" + token + ")", "lock_version": comment.LockVersion,
		}).AssertFound()
		_, path, ok := strings.Cut(client.Find[models.Comment](key).Body, "/storage/")
		if !ok {
			t.Fatalf("comment %v holds no screenshot", key)
		}
		screenshots = append(screenshots, strings.TrimSuffix(path, ")"))
	}

	halogentest.CallBulkAction(admin.From(queue).WithoutRedirects(), queue, "delete", keys, nil).AssertFound()
	undo := halogentest.UndoURL(t, admin.Get(queue+"?filter[trashed]=0").AssertOK())
	public.AssertExists(screenshots[0]).AssertExists(screenshots[1])
	admin.From(queue).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.CallBulkAction(admin.From(queue).WithoutRedirects(), queue, "delete", keys, nil).AssertFound()
	public.AssertExists(screenshots[0]).AssertExists(screenshots[1])

	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "force-delete", nil).AssertFound()
	public.AssertMissing(screenshots[0]).AssertExists(screenshots[1])
	halogentest.CallBulkAction(admin.From(queue).WithoutRedirects(), queue, "force-delete", keys[1:], nil).AssertFound()
	public.AssertMissing(screenshots[1])
}

func TestTheModeratorWorksUnderThePostsViewPolicy(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	comment := client.Find[models.Comment](1)
	post := fmt.Sprintf("/admin/forge/posts/%d", comment.PostID)
	page := post + "/comments"
	manager := post + "/relations/comments/1/actions/"
	moderator.Get(post + "/edit").AssertForbidden()
	halogentest.ReadRelationManager(t, moderator.Get(page).AssertOK(), "comments").AssertCanSeeTableRecords(1).AssertRecordActionVisible(1, "approve")
	moderator.From(page).WithoutRedirects().WithHeader("If-Match", "*").PostJSON(manager+"approve", map[string]any{}).AssertFound()
	undo := halogentest.UndoURL(t, moderator.Get(page).AssertOK())
	moderator.From(page).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	c := client.Find[models.Comment](1)
	if c.Status != models.CommentStatusPending {
		t.Fatalf("undo left %s", c.Status)
	}
	editor := tests.As(t, client, models.RoleEditor)
	editor.From(page).WithoutRedirects().PostJSON(manager+"delete", map[string]any{}).AssertFound()
	deleted := editor.Get(page).AssertOK()
	halogentest.ReadRelationManager(t, deleted, "comments").AssertCanNotSeeTableRecords(1)
	undo = halogentest.UndoURL(t, deleted)
	if !strings.Contains(undo, "/comments/undo/") {
		t.Fatal(undo)
	}
	editor.From(page).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.ReadRelationManager(t, editor.Get(page).AssertOK(), "comments").AssertCanSeeTableRecords(1)
}

func TestThePostsThreadLeavesOutDeletedComments(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin)
	c := client.Find[models.Comment](1)
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "delete", nil).AssertFound()
	want, err := model.Query[models.Comment]().WhereEq("post_id", c.PostID).WhereNull("deleted_at").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	view := admin.Get(fmt.Sprintf("/admin/forge/posts/%d", c.PostID)).AssertOK()
	comments := view.ReloadOnly("lazyEntries.comments").AssertOK().Prop[[]map[string]any]("lazyEntries.comments.values.comments")
	if len(comments) != want {
		t.Errorf("the post shows %d comments, want %d", len(comments), want)
	}
}

func TestDeleteOnlyOffersRestoreToAnEditor(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	halogentest.CallAction(moderator.From(queue).WithoutRedirects(), queue+"/1", "delete", nil).AssertFound()
	halogentest.AssertNoToastAction(t, moderator.Get(queue+"?tab=pending").AssertOK(), "restore")
	editor := tests.As(t, client, models.RoleEditor)
	halogentest.CallAction(editor.From(queue).WithoutRedirects(), queue+"/2", "delete", nil).AssertFound()
	restore := halogentest.ToastActionURL(t, editor.Get(queue).AssertOK(), "restore")
	moderator.PostJSON(restore, map[string]any{}).AssertForbidden()
	editor.From(queue).WithoutRedirects().PostJSON(restore, map[string]any{}).AssertFound()
	c := client.Find[models.Comment](2)
	if c.DeletedAt != nil {
		t.Fatalf("restore left %v", c.DeletedAt)
	}
}
