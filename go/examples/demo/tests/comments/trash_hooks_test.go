package comments

import (
	"context"
	"net/http"
	"slices"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

// The magazine restores any comment, so this stand has one place a post, as an event has seats.
func TestTheHooksOfTheTrashRefuseWithTheirMessageAndLeaveNothingWritten(t *testing.T) {
	const taken, list = "The place is taken.", "/fixture/comments"
	var steps []string
	step := func(name string) func(context.Context, *models.Comment) error {
		return func(context.Context, *models.Comment) error {
			steps = append(steps, name)
			return nil
		}
	}
	ran := func(want ...string) {
		t.Helper()
		if !slices.Equal(steps, want) {
			t.Errorf("the hooks ran as %v, want %v", steps, want)
		}
		steps = nil
	}
	policy := open[models.Comment]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	client := fixture(t, panels.NewResource[models.Comment]().WithoutTenantScope().
		Policy(policy).
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		Table(func(c *models.Comment) *table.Table {
			return table.New(table.NewTextColumn(&c.AuthorName)).Filters(table.NewTrashedFilter())
		}).
		RecordActions(action.NewDeleteAction(), action.NewRestoreAction(), action.NewForceDeleteAction()).
		ToolbarActions(action.NewDeleteBulkAction(), action.NewRestoreBulkAction(), action.NewForceDeleteBulkAction()).
		BeforeDelete(step("BeforeDelete")).
		BeforeRestore(func(ctx context.Context, c *models.Comment) error {
			_ = step("BeforeRestore")(ctx, c)
			_, err := model.Query[models.Comment]().WhereEq("id", c.ID).Update(ctx, db.Values{"status": models.CommentStatusPending})
			return err
		}).
		// Refuses once the record is out of the trash, so that the restore itself has to go back too.
		AfterRestore(func(ctx context.Context, c *models.Comment) error {
			placed, err := model.Query[models.Comment]().WhereEq("post_id", c.PostID).WhereNull("deleted_at").Count(ctx)
			if err != nil {
				return err
			}
			if placed > 1 {
				return web.Errorf(http.StatusConflict, taken)
			}
			return step("AfterRestore")(ctx, c)
		}).
		BeforeForceDelete(func(ctx context.Context, c *models.Comment) error {
			if c.Status == models.CommentStatusApproved {
				return web.Errorf(http.StatusConflict, "An approved reader stays on file.")
			}
			return step("BeforeForceDelete")(ctx, c)
		}).
		AfterForceDelete(step("AfterForceDelete")))
	ctx := client.Context()
	comments, err := model.Query[models.Comment]().OrderBy("id").Limit(2).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	first, second := comments[0].ID, comments[1].ID
	if _, err := model.Query[models.Comment]().WhereNotIn("id", []int64{first, second}).Delete(ctx); err != nil {
		t.Fatal(err)
	}
	if _, err := model.Query[models.Comment]().WhereIn("id", []int64{first, second}).
		Update(ctx, db.Values{"post_id": comments[0].PostID, "status": models.CommentStatusApproved}); err != nil {
		t.Fatal(err)
	}
	admin := tests.As(t, client, models.RoleAdmin)
	at := func(comment int64) string { return list + "/" + strconv.FormatInt(comment, 10) }
	told := func(status schema.Status, title string) {
		t.Helper()
		halogentest.AssertNotified(t, admin.Get(list).AssertOK(), status, title)
	}
	refused := func() {
		t.Helper()
		if c := client.Find[models.Comment](second); c.DeletedAt == nil || c.Status != models.CommentStatusApproved {
			t.Errorf("the refused restore left the comment deleted at %v and %s", c.DeletedAt, c.Status)
		}
	}

	halogentest.CallBulkAction(admin.From(list).WithoutRedirects(), list, "delete", []any{first, second}, nil).AssertFound()
	ran("BeforeDelete", "BeforeDelete")
	undo := halogentest.UndoURL(t, admin.Get(list).AssertOK())
	// The toast of the delete restores the one that has a place, and says why the other has none.
	admin.From(list).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotification(t, admin.Get(list).AssertOK(), halogen.NewNotification("Undone").Status(schema.StatusWarning).Body(taken))
	ran("BeforeRestore", "AfterRestore", "BeforeRestore")
	if c := client.Find[models.Comment](first); c.DeletedAt != nil || c.Status != models.CommentStatusPending {
		t.Errorf("the restore left the comment deleted at %v and %s", c.DeletedAt, c.Status)
	}
	refused()

	halogentest.CallAction(admin.From(list).WithoutRedirects(), at(second), "restore", nil).AssertFound()
	told(schema.StatusDanger, taken)
	refused()
	halogentest.CallBulkAction(admin.From(list).WithoutRedirects(), list, "restore", []any{second}, nil).AssertFound()
	told(schema.StatusDanger, "Restore: done for 0, skipped 1")
	refused()
	steps = nil

	halogentest.CallAction(admin.From(list).WithoutRedirects(), at(second), "force-delete", nil).AssertFound()
	told(schema.StatusDanger, "An approved reader stays on file.")
	halogentest.CallAction(admin.From(list).WithoutRedirects(), at(first), "delete", nil).AssertFound()
	halogentest.CallBulkAction(admin.From(list).WithoutRedirects(), list, "force-delete", []any{first, second}, nil).AssertFound()
	ran("BeforeDelete", "BeforeForceDelete", "AfterForceDelete")
	client.AssertDatabaseMissing("comments", map[string]any{"id": first})
	client.AssertDatabaseHas("comments", map[string]any{"id": second})
}
