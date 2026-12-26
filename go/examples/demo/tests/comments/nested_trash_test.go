package comments

import (
	"fmt"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The magazine moderates its comments in one queue, so none of its nested resources has a trash.
func threads(t *testing.T) (client *laraveltest.Client, thread string, own [2]int64, other int64) {
	t.Helper()
	posts := panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	replies := panels.NewResource[models.Comment]().WithoutTenantScope().
		ParentResource(posts, func(c *models.Comment) **models.Post { return &c.Post }).
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		Policy(Policy[models.Comment]{
			ViewAny: policies.ViewAnyComments, Create: policies.CreateComment, Update: policies.ModerateComment, Delete: policies.ModerateComment, Restore: policies.RestoreComment, ForceDelete: policies.ForceDeleteComment,
		}).
		Form(func(c *models.Comment) *form.Form { return form.New(form.NewTextInput(&c.AuthorName).Required()) }).
		Table(func(c *models.Comment) *table.Table {
			return table.New(table.NewTextColumn(&c.AuthorName)).Filters(table.NewTrashedFilter())
		}).
		RecordActions(action.NewDeleteAction(), action.NewRestoreAction(), action.NewForceDeleteAction()).
		ToolbarActions(action.NewDeleteBulkAction(), action.NewRestoreBulkAction(), action.NewForceDeleteBulkAction())
	posts.RelationManagers(halogen.NewResourceRelationManager(replies))
	client = fixture(t, posts, replies)

	comments, err := model.Query[models.Comment]().WhereNull("deleted_at").OrderBy("id").Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	byPost := map[int64][]int64{}
	for _, comment := range comments {
		byPost[comment.PostID] = append(byPost[comment.PostID], comment.ID)
	}
	post := slices.IndexFunc(comments, func(c models.Comment) bool { return len(byPost[c.PostID]) > 1 })
	stranger := slices.IndexFunc(comments, func(c models.Comment) bool { return c.PostID != comments[post].PostID })
	held := byPost[comments[post].PostID]

	return client, fmt.Sprintf("/fixture/posts/%d", comments[post].PostID), [2]int64{held[0], held[1]}, comments[stranger].ID
}

func isDeleted(client *laraveltest.Client, comment int64) bool {
	return client.Find[models.Comment](comment).DeletedAt != nil
}

func TestANestedResourceKeepsItsTrashUnderTheParentRecord(t *testing.T) {
	client, thread, own, other := threads(t)
	list := thread + "/comments"
	admin := tests.As(t, client, models.RoleAdmin)
	events := eventtest.New(client)
	run := func(browser *webtest.Client, comment int64, name string) *webtest.Response {
		return halogentest.CallAction(browser.From(list).WithoutRedirects(), fmt.Sprintf("%s/%d", list, comment), name, nil)
	}
	read := func(filter string) *halogentest.ListPage {
		return halogentest.ReadList(t, admin.Get(list+filter).AssertOK())
	}

	run(admin, own[0], "delete").AssertFound()
	restore := halogentest.ToastActionURL(t, admin.Get(list).AssertOK(), "restore")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordDeleted) bool { return "/fixture/"+e.Resource == list })
	read("").AssertTableFilterExists("trashed").AssertCanSeeTableRecords(own[1]).AssertCanNotSeeTableRecords(own[0])
	read("?filter[trashed]=0").AssertCanSeeTableRecords(own[0]).AssertCanNotSeeTableRecords(own[1])
	admin.From(list).WithoutRedirects().PostJSON(restore, map[string]any{}).AssertFound()
	if isDeleted(client, own[0]) {
		t.Fatal("the toast's Restore left the comment in the trash")
	}

	// A moderator deletes, an editor restores and an admin alone deletes for good.
	moderator, editor := tests.As(t, client, models.RoleModerator), tests.As(t, client, models.RoleEditor)
	run(moderator, own[0], "delete").AssertFound()
	halogentest.AssertNoToastAction(t, moderator.Get(list).AssertOK(), "restore")
	run(moderator, own[0], "restore").AssertForbidden()
	run(editor, own[0], "force-delete").AssertForbidden()
	run(editor, own[0], "restore").AssertFound()
	run(admin, own[0], "delete").AssertFound()
	run(admin, own[0], "force-delete").AssertRedirect(list)
	client.AssertDatabaseMissing("comments", map[string]any{"id": own[0]})

	// Another post's comment stays out of reach.
	if _, err := model.Query[models.Comment]().WhereEq("id", other).Update(client.Context(), db.Values{"deleted_at": time.Now().UTC()}); err != nil {
		t.Fatal(err)
	}
	read("?filter[trashed]=1").AssertCanNotSeeTableRecords(other)
	for name, title := range map[string]string{"restore": "Restore: done for 0, skipped 1", "force-delete": "Delete permanently: done for 0, skipped 1"} {
		run(admin, other, name).AssertNotFound()
		halogentest.CallBulkAction(admin.From(list).WithoutRedirects(), list, name, []any{other}, nil).AssertFound()
		halogentest.AssertNotified(t, admin.Get(list).AssertOK(), schema.StatusDanger, title)
	}
	if !isDeleted(client, other) {
		t.Error("another post's comment left the trash")
	}
}

func TestANestedResourcesManagerListsNoTrashAndOffersItsRestore(t *testing.T) {
	client, thread, own, _ := threads(t)
	admin := tests.As(t, client, models.RoleAdmin)
	manager := halogentest.NewRelationManager(thread, "comments")

	manager.CallAction(admin.WithoutRedirects(), own[0], "delete", nil).AssertFound()
	page := manager.Query("filter[trashed]", "1").Page(admin).AssertOK()
	listed := halogentest.ReadRelationManager(t, page, "comments").AssertCanSeeTableRecords(own[1]).AssertCanNotSeeTableRecords(own[0])
	if filters := listed.Table.Resource.Table.Filters; len(filters) > 0 {
		t.Errorf("the manager offers the filters %v", filters)
	}
	undo := halogentest.UndoURL(t, page)
	if !strings.Contains(undo, thread+"/comments/undo/") {
		t.Errorf("the toast restores through %s", undo)
	}
	admin.From(thread+"/edit").WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	if isDeleted(client, own[0]) {
		t.Error("the manager's Restore left the comment in the trash")
	}

	manager.CallBulkAction(admin.WithoutRedirects(), "delete", []any{own[0], own[1]}, nil).AssertFound()
	undo = halogentest.UndoURL(t, admin.Get(thread+"/edit").AssertOK())
	admin.From(thread+"/edit").WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	if isDeleted(client, own[0]) || isDeleted(client, own[1]) {
		t.Error("the bulk Restore left a comment in the trash")
	}
}
