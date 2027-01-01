package posts

import (
	"context"
	"runtime"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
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

// publishing is a panel whose posts run the action on a selection.
func publishing(run action.Bulk[models.Post, models.User, struct{}]) *halogen.Panel[models.User] {
	return halogen.NewPanel("desk", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Publication]().
		DatabaseNotifications(admin.Notifications).
		Resources(panels.NewResource[models.Post]().
			TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
			Policy(Policy[models.Post]{
				ViewAny: policies.ViewAnyPosts,
				Create:  policies.CreatePost,
				View:    policies.ViewPost,
				Update:  policies.UpdatePost,
				Delete:  policies.DeletePost,
			}).
			Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
			Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
			ToolbarActions(action.NewBulkAction(run)))
}

// A queued atomic run that outlasts its job's timeout writes nothing: the job stops while the first post waits, its
// transaction rolls back, and every post fails as out of time.
func TestAQueuedAtomicRunPastItsTimeoutPublishesNothing(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, publishing(publishUnhurried{}))
	}))
	ctx := client.Context()
	keys := []int64{5, 6}
	if _, err := model.Query[models.Post]().WhereIn("id", keys).Update(ctx, db.Values{"published": false}); err != nil {
		t.Fatal(err)
	}
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.CallBulkAction(editor, "/desk/forge/posts", "publish-unhurried", []any{keys[0], keys[1]}, nil).AssertFound()
	halogentest.AssertBulkBatch(t, fake, 1)
	batch := halogentest.QueuedRun(t, fake, "posts")
	for _, job := range batch.Jobs {
		client.Attempt(job.(queue.Job)).AssertFailed()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "posts")).AssertSucceeded()

	for _, key := range keys {
		if client.Find[models.Post](key).Published {
			t.Errorf("post %d was published", key)
		}
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleEditor), func(n schema.Notification) bool {
		return n.Title == "Publish: done for 0, skipped 2" && n.Body != nil && *n.Body == "2 failed: out of time." &&
			n.Status == schema.StatusDanger
	})
}

// publishEach publishes each post on its own, and waits past its run's timeout on the second.
type publishEach struct{}

func (publishEach) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Publish").Queued().Timeout(3 * time.Second)
}

func (publishEach) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (publishEach) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) error {
	if post.ID == 6 {
		<-ctx.Done()
		return context.Cause(ctx)
	}

	return model.Update(ctx, post, db.Values{"published": true})
}

func TestAQueuedRunPastItsTimeoutTellsWhichPostsItPublished(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, publishing(publishEach{}))
	}))
	ctx := client.Context()
	if _, err := model.Query[models.Post]().WhereIn("id", []int64{5, 6, 7}).Update(ctx, db.Values{"published": false}); err != nil {
		t.Fatal(err)
	}
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.CallBulkAction(editor, "/desk/forge/posts", "publish-each", []any{5, 6, 7}, nil).AssertFound()
	batch := halogentest.QueuedRun(t, fake, "posts")
	client.Attempt(batch.Jobs[0].(queue.Job)).AssertFailed()
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "posts")).AssertSucceeded()

	if !client.Find[models.Post](5).Published || client.Find[models.Post](6).Published || client.Find[models.Post](7).Published {
		t.Errorf("the run published %t, %t and %t", client.Find[models.Post](5).Published, client.Find[models.Post](6).Published, client.Find[models.Post](7).Published)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleEditor), func(n schema.Notification) bool {
		return n.Title == "Publish: done for 1, skipped 2" && n.Body != nil && *n.Body == "1 failed: out of time. 1 not attempted: out of time."
	})
}

// A worker that is killed on the second post leaves the job unended.
func TestAKilledRunTellsWhichPostsItPublished(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, publishing(publishUntilKilled{}))
	}))
	ctx := client.Context()
	if _, err := model.Query[models.Post]().WhereIn("id", []int64{5, 6, 7}).Update(ctx, db.Values{"published": false}); err != nil {
		t.Fatal(err)
	}
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.CallBulkAction(editor, "/desk/forge/posts", "publish-until-killed", []any{5, 6, 7}, nil).AssertFound()
	batch := halogentest.QueuedRun(t, fake, "posts")
	ended := make(chan struct{})
	go func() {
		defer close(ended)
		client.Attempt(batch.Jobs[0].(queue.Job))
	}()
	<-ended
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "posts")).AssertSucceeded()

	if !client.Find[models.Post](5).Published || client.Find[models.Post](6).Published || client.Find[models.Post](7).Published {
		t.Errorf("the run published %t, %t and %t", client.Find[models.Post](5).Published, client.Find[models.Post](6).Published, client.Find[models.Post](7).Published)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleEditor), func(n schema.Notification) bool {
		return n.Title == "Publish: done for 1, skipped 2" && n.Body != nil && *n.Body == "1 failed: out of time. 1 not attempted: out of time."
	})
}

type publishUntilKilled struct{}

func (publishUntilKilled) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Publish").Queued()
}

func (publishUntilKilled) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (publishUntilKilled) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) error {
	if post.ID == 6 {
		runtime.Goexit()
	}

	return model.Update(ctx, post, db.Values{"published": true})
}
