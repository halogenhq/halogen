package panel

import (
	"fmt"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The module's own tests cover the cards, the lists and the actions.
func TestTheEditorsAndTheAdminsSeeTheQueuedWorkAndTheViewersDont(t *testing.T) {
	client := tests.New(t)
	for _, page := range []string{"queues", "failed-jobs", "finished-jobs", "batches", "workflow-runs", "schedule", "operations-tasks"} {
		url := "/admin/forge/operations/" + page
		for _, role := range []models.Role{models.RoleAdmin, models.RoleEditor} {
			tests.As(t, client, role).Get(url).AssertOK()
		}
		for _, role := range []models.Role{models.RoleAuthor, models.RoleViewer} {
			tests.As(t, client, role).Get(url).AssertForbidden()
		}
	}
}

// Rebuilding the search index is a task on the search queue, as one job that
// puts every post of the title back, and none of its sister title's, then
// tells the editor how many it holds. A second rebuild meanwhile is refused,
// and the Tasks page says who started the last one. The editor reads the
// panel in Vietnamese, the action's label from The Forge's lang file included.
func TestTheSearchIndexIsRebuiltOnTheQueueForTheTitlesPosts(t *testing.T) {
	const page = "/admin/forge/operations/operations-tasks"
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	posts, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).OrderBy("id").Get(ctx)
	if err != nil || len(posts) < 2 {
		t.Fatalf("the seed has %d posts of The Forge: %v", len(posts), err)
	}
	elsewhere, err := model.Query[models.Post]().Where("publication_id", "<>", forge.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	queue := queuetest.New(client)
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor).From(page)
	rebuild := func() *webtest.Response {
		return halogentest.CallAction(editor, page+"/rebuild-search-index", "rebuild-search-index", nil)
	}

	rebuild().
		AssertRedirect(page).
		AssertProp("queuedRuns.0.label", "Xây dựng lại chỉ mục tìm kiếm")
	halogentest.AssertNotified(t, rebuild(), schema.StatusWarning, "Xây dựng lại chỉ mục tìm kiếm đang chạy rồi")
	if batches := queue.Batches(); len(batches) != 1 || batches[0].Queue != "search" {
		t.Fatalf("the rebuilds queued %d batches", len(batches))
	}

	batch := halogentest.QueuedRun(t, queue, "operations/operations-tasks")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "operations/operations-tasks")).AssertSucceeded()
	for _, post := range []models.Post{posts[0], posts[len(posts)-1]} {
		halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", post.ID, func(e halogen.StoredActivity[models.User]) bool {
			return e.Event == "reindexed" && e.Tenant == fmt.Sprint(forge.ID)
		})
	}
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "posts", elsewhere.ID)
	staff := tests.Staff(t, ctx, models.RoleEditor)
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, staff, func(n schema.Notification) bool {
		return n.Title == fmt.Sprintf("Chỉ mục tìm kiếm có %d bài viết của ấn phẩm", len(posts)) && n.Status == schema.StatusSuccess
	})

	// The seed's own rebuild is the older one.
	editor.Get(page).AssertOK().
		AssertProp("records.data.0.outcome", "succeeded").
		AssertProp("records.data.0.started_by", staff.Name+" (Biên tập viên)")
	editor.Get(page+"/rebuild-search-index").AssertOK().
		AssertProp("record.runs.1.values.outcome", "succeeded").
		AssertPropMissing("record.runs.2")
}
