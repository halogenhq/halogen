package posts

import (
	"context"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// publishUnhurried publishes a post, then waits past its run's timeout, as a slow call would.
type publishUnhurried struct{}

func (publishUnhurried) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Publish").Atomic().Queued().Timeout(time.Second)
}

func (publishUnhurried) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (publishUnhurried) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) error {
	if err := model.Update(ctx, post, db.Values{"published": true}); err != nil {
		return err
	}
	select {
	case <-ctx.Done():
		return context.Cause(ctx)
	case <-time.After(2 * time.Second):
		return nil
	}
}

// A queued atomic run that outlasts its job's timeout writes nothing: the job stops while the first post waits, its
// transaction rolls back, and every post fails as out of time.
func TestAQueuedAtomicRunPastItsTimeoutPublishesNothing(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, halogen.NewPanel("desk", policies.Admin.ViewPanel).
			Renderer(react.New()).
			Tenant[models.Publication]().
			DatabaseNotifications(admin.Notifications).
			Resources(panels.NewResource[models.Post]().
				TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
				Policy(Policy[models.Post]{
					ViewAny: policies.Posts.ViewAny,
					Create:  policies.Posts.Create,
					View:    policies.Posts.View,
					Update:  policies.Posts.Update,
					Delete:  policies.Posts.Delete,
				}).
				Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
				Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
				ToolbarActions(action.NewBulkAction(publishUnhurried{}))))
	}))
	ctx := client.Context()
	keys := []int64{5, 6}
	if _, err := model.Query[models.Post]().WhereIn("id", keys).Update(ctx, db.Values{"published": false}); err != nil {
		t.Fatal(err)
	}
	queue := queuetest.New(client)
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.CallBulkAction(editor, "/desk/forge/posts", "publish-unhurried", []any{keys[0], keys[1]}, nil).AssertFound()
	halogentest.AssertBulkBatch(t, queue, 1)
	batch := halogentest.QueuedRun(t, queue, "posts")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertFailed()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "posts")).AssertSucceeded()

	for _, key := range keys {
		if client.Find[models.Post](key).Published {
			t.Errorf("post %d was published", key)
		}
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleEditor), func(n schema.Notification) bool {
		return n.Title == "Publish: done for 0, skipped 2." && n.Body != nil && *n.Body == "2 failed: out of time." &&
			n.Status == schema.StatusDanger
	})
}
