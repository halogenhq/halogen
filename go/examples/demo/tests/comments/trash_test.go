package comments

import (
	"encoding/json/jsontext"
	"fmt"
	"net/url"
	"strings"
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

const queue = "/admin/forge/comments"

func TestAnApprovalIsUndoneOnceByItsModerator(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	admin := as(client.Client.NewBrowser(), "admin")
	events := eventtest.New(client)
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "approve", nil).AssertFound()
	undo := halogentest.UndoURL(t, admin.Get(queue).AssertOK())
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Resource == "comments" && e.Action == "approve" && len(e.Changes) == 1
	})
	as(client.Client.NewBrowser(), "editor").PostJSON(undo, map[string]any{}).AssertNotFound()
	admin.PostJSON(strings.Replace(undo, "/comments/", "/posts/", 1), map[string]any{}).AssertNotFound()
	admin.From(queue).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, admin.Get(queue).AssertOK(), schema.StatusSuccess, "Undone.")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		return e.Resource == "comments" && len(e.Changes) == 1 && e.Changes[0].Field == "status"
	})
	comment, err := model.Find[models.Comment](ctx, 1)
	if err != nil || comment.Status != models.CommentStatusPending {
		t.Fatalf("undo left %s, %v", comment.Status, err)
	}
	admin.PostJSON(undo, map[string]any{}).AssertNotFound()
}

func TestABulkUndoKeepsALaterDecisionAndClosingForgetsIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")
	halogentest.CallBulkAction(admin.From(queue).WithoutRedirects(), queue, "approve-selected", []string{"1", "2"}, nil).AssertFound()
	undo := halogentest.UndoURL(t, admin.Get(queue).AssertOK())
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/2", "mark-as-spam", nil).AssertFound()
	admin.From(queue).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, admin.Get(queue).AssertOK(), schema.StatusWarning, "Undone.")
	for id, want := range map[int]models.CommentStatus{1: models.CommentStatusPending, 2: models.CommentStatusSpam} {
		c, err := model.Find[models.Comment](ctx, id)
		if err != nil || c.Status != want {
			t.Errorf("comment %d = %s, want %s, %v", id, c.Status, want, err)
		}
	}
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "approve", nil).AssertFound()
	undo = halogentest.UndoURL(t, admin.Get(queue).AssertOK())
	admin.DeleteJSON(undo).AssertNoContent()
	admin.PostJSON(undo, map[string]any{}).AssertNotFound()
}

func TestBulkRestoreAndErasureReportWrites(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")
	events := eventtest.New(client)
	keys := []string{"1", "2"}
	run := func(action string) {
		halogentest.CallBulkAction(admin.From(queue).WithoutRedirects(), queue, action, keys, nil).AssertFound()
	}
	run("delete")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordDeleted) bool { return e.Resource == "comments" && fmt.Sprint(e.Key) == "1" })
	undo := halogentest.UndoURL(t, admin.Get(queue+"?filter[trashed]=0").AssertOK())
	admin.From(queue).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, admin.Get(queue).AssertOK(), schema.StatusSuccess, "Undone.")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool { return e.Resource == "comments" && fmt.Sprint(e.Key) == "2" })
	run("delete")
	run("restore")
	for _, key := range keys {
		c, err := model.Find[models.Comment](ctx, key)
		if err != nil || c.DeletedAt != nil {
			t.Fatalf("comment %s still in trash, %v", key, err)
		}
	}
	run("delete")
	run("force-delete")
	admin.Get(queue + "/1/edit").AssertNotFound()
	admin.Get(queue + "/2/edit").AssertNotFound()
}

func TestTheModeratorWorksUnderThePostsViewPolicy(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	moderator := as(client.Client.NewBrowser(), "moderator")
	comment, err := model.Find[models.Comment](ctx, 1)
	if err != nil {
		t.Fatal(err)
	}
	post := fmt.Sprintf("/admin/forge/posts/%d", comment.PostID)
	page := post + "/comments"
	manager := post + "/relations/comments/1/actions/"
	moderator.Get(post + "/edit").AssertForbidden()
	halogentest.ReadRelationManager(t, moderator.Get(page).AssertOK(), "comments").AssertCanSeeRecords(1).AssertRecordActionVisible(1, "approve")
	moderator.From(page).WithoutRedirects().PostJSON(manager+"approve", map[string]any{}).AssertFound()
	undo := halogentest.UndoURL(t, moderator.Get(page).AssertOK())
	moderator.From(page).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	c, err := model.Find[models.Comment](ctx, 1)
	if err != nil || c.Status != models.CommentStatusPending {
		t.Fatalf("undo left %s, %v", c.Status, err)
	}
	editor := as(client.Client.NewBrowser(), "editor")
	editor.From(page).WithoutRedirects().PostJSON(manager+"delete", map[string]any{}).AssertFound()
	deleted := editor.Get(page).AssertOK()
	halogentest.ReadRelationManager(t, deleted, "comments").AssertCanNotSeeRecords(1)
	undo = halogentest.UndoURL(t, deleted)
	if !strings.Contains(undo, "/comments/undo/") {
		t.Fatal(undo)
	}
	editor.From(page).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.ReadRelationManager(t, editor.Get(page).AssertOK(), "comments").AssertCanSeeRecords(1)
}

func TestThePostsCountAndThreadLeaveOutDeletedComments(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")
	c, err := model.Find[models.Comment](ctx, 1)
	if err != nil {
		t.Fatal(err)
	}
	post, err := model.Find[models.Post](ctx, c.PostID)
	if err != nil {
		t.Fatal(err)
	}
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "delete", nil).AssertFound()
	want, err := model.Query[models.Comment]().WhereEq("post_id", c.PostID).WhereNull("deleted_at").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	// InnoDB drops the short tokens in 1.92 when the version is a separate search term.
	list := admin.Get("/admin/forge/posts?search=" + url.QueryEscape(`"`+post.Title+`"`)).AssertOK()
	rows := list.Prop[[]models.Post]("records.data")
	if len(rows) == 0 || rows[0].ID != post.ID || rows[0].CommentsCount == nil || *rows[0].CommentsCount != int64(want) {
		t.Fatalf("expected %d comments for %s, got %s", want, post.Title, list.Prop[jsontext.Value]("records.data"))
	}
	view := admin.Get(fmt.Sprintf("/admin/forge/posts/%d", post.ID)).AssertOK()
	comments := view.ReloadOnly("lazyEntries.dates-words-and-comments").AssertOK().Prop[[]map[string]any]("lazyEntries.dates-words-and-comments.values.comments")
	if len(comments) != want {
		t.Errorf("the post shows %d comments, want %d", len(comments), want)
	}
}

func TestDeleteOnlyOffersRestoreToAnEditor(t *testing.T) {
	client := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	moderator := as(client.Client.NewBrowser(), "moderator")
	halogentest.CallAction(moderator.From(queue).WithoutRedirects(), queue+"/1", "delete", nil).AssertFound()
	halogentest.AssertNoToastAction(t, moderator.Get(queue+"?tab=pending").AssertOK(), "restore")
	editor := as(client.Client.NewBrowser(), "editor")
	halogentest.CallAction(editor.From(queue).WithoutRedirects(), queue+"/2", "delete", nil).AssertFound()
	restore := halogentest.ToastActionURL(t, editor.Get(queue).AssertOK(), "restore")
	moderator.PostJSON(restore, map[string]any{}).AssertForbidden()
	editor.From(queue).WithoutRedirects().PostJSON(restore, map[string]any{}).AssertFound()
	c, err := model.Find[models.Comment](client.Context(), 2)
	if err != nil || c.DeletedAt != nil {
		t.Fatalf("restore left %v, %v", c.DeletedAt, err)
	}
}
