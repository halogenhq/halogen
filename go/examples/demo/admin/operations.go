package admin

import (
	"context"
	"time"

	operations "github.com/halogenhq/halogen-operations/go"
	monitor "github.com/spatie/laravel-schedule-monitor-go"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
	"demo/policies"
)

// The queue that sends the issues and the exports, the jobs that failed for
// good or finished, the schedule's tasks and the one that the editors start,
// in the Operations cluster. The Forge's own migration creates the monitor's
// tables, since MySQL and MariaDB refuse the name of a foreign key of its own
// migrations (spatie/laravel-schedule-monitor-go#2).
func queuedWork() *operations.Plugin[models.User] {
	return operations.New[models.User]().
		Cluster(Operations).
		FinishedJobs().
		Tasks(operations.NewTask(RebuildSearchIndex{})).
		ScheduleMonitor(func(cfg *monitor.Config) { cfg.Migrations = false })
}

// RebuildSearchIndex puts every post of the title into the website's search
// index again, as each save does for its own post, such as after the search
// engine's settings change. A title's archive takes longer than a request,
// so it runs on the search queue's own worker, one rebuild at a time, for up
// to half an hour.
type RebuildSearchIndex struct{}

// Definition queues the rebuild on the search queue, one at a time.
func (RebuildSearchIndex) Definition(d *action.Definition[operations.Task, struct{}]) *action.Definition[operations.Task, struct{}] {
	return d.Label("Rebuild the search index").PastLabel("Rebuilt the search index").
		Icon(schema.IconScanSearch).
		RequiresConfirmation().
		ModalDescription("Runs in the background").
		Queue("search").
		Timeout(30 * time.Minute).
		WithoutOverlapping()
}

// Authorize admits the staff who may change the settings.
func (RebuildSearchIndex) Authorize(ctx context.Context, user *models.User, _ *operations.Task) error {
	return policies.UpdateSettings()(ctx, user)
}

// Handle reindexes each post of the title and says how many the index holds.
func (RebuildSearchIndex) Handle(ctx context.Context, _ *operations.Task, user *models.User, _ struct{}) (*action.Result, error) {
	publication, _ := tenancy.Key[int64](ctx)
	posts, err := model.Query[models.Post]().WhereEq("publication_id", publication).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, post := range posts {
		if err := reindex(ctx, post.ID, user.AuthIdentifier()); err != nil {
			return nil, err
		}
	}
	return action.Success(lang.Choice(ctx, len(posts), "The search index holds the title's one post", "The search index holds the title's :count posts")), nil
}
