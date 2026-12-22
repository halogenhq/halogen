package operations

import (
	"context"
	"errors"
	"log/slog"
	"strconv"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// FailedJob is a job that failed for good. Its payload stays out, since it
// may hold a reset link or a customer's data.
type FailedJob struct {
	JobID string `json:"job_id"`
	// Job is the job's name, when its payload names it.
	Job        *string   `json:"job"`
	Connection string    `json:"connection"`
	Queue      string    `json:"queue"`
	Error      string    `json:"error"`
	FailedAt   time.Time `json:"failed_at"`
}

type failedJobRecord struct {
	JobID      string
	Connection string
	Queue      string
	Payload    []byte
	Error      string
	FailedAt   time.Time
}

func (r failedJobRecord) job() FailedJob {
	return FailedJob{
		JobID: r.JobID, Job: textOf(queue.FailedJob{Payload: r.Payload}.Name()), Connection: r.Connection, Queue: r.Queue,
		Error: r.Error, FailedAt: r.FailedAt,
	}
}

// FailedJobs lists, reads and forgets the jobs that failed for good, newest
// first.
type FailedJobs[U User] struct{}

// The table that the application's queue configuration names, on its
// connection, or nil where the application discards its failed jobs.
func failedJobs(ctx context.Context) (context.Context, *db.Query) {
	if queue.From(ctx).Failed() == nil {
		return ctx, nil
	}
	failed := config.From(ctx).Queue.Failed
	if failed.Connection != "" {
		ctx = db.Connection(ctx, failed.Connection)
	}

	return ctx, db.Table(failed.Table)
}

// Capabilities returns the columns that the list sorts by, and that it
// searches.
func (FailedJobs[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"job_id", "failed_at"}, Searchable: true}
}

// Records returns the page of failed jobs that query asks for.
func (FailedJobs[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[FailedJob], error) {
	page := halogen.SourcePage[FailedJob]{Total: new(0)}
	ctx, jobs := failedJobs(ctx)
	if jobs == nil {
		return page, nil
	}
	if query.Search != "" {
		jobs = jobs.WhereGroup(func(q *db.Query) *db.Query {
			return q.WhereContains("queue", query.Search).OrWhereGroup(func(q *db.Query) *db.Query {
				return q.WhereContains("error", query.Search)
			})
		})
	}
	total, err := jobs.Count(ctx)
	if err != nil {
		return page, err
	}
	records, err := sorted(jobs, query).Get[failedJobRecord](ctx)
	if err != nil {
		return page, err
	}
	page.Total = new(total)
	for _, record := range records {
		page.Rows = append(page.Rows, record.job())
	}

	return page, nil
}

// The page of rows that query asks for, in its order.
func sorted(rows *db.Query, query halogen.SourceQuery) *db.Query {
	for _, level := range query.Sort {
		if level.Descending {
			rows = rows.OrderByDesc(level.Name)
		} else {
			rows = rows.OrderBy(level.Name)
		}
	}

	return rows.Offset(query.Offset()).Limit(query.PerPage)
}

// Find returns the failed job whose ID is key, or nil.
func (FailedJobs[U]) Find(ctx context.Context, key string, _ *U) (*FailedJob, error) {
	ctx, jobs := failedJobs(ctx)
	if jobs == nil {
		return nil, nil
	}
	records, err := jobs.Where("job_id", "=", key).Limit(1).Get[failedJobRecord](ctx)
	if err != nil || len(records) == 0 {
		return nil, err
	}

	return new(records[0].job()), nil
}

// Exists reports whether a failed job's ID is key. Whoever may list the
// failed jobs finds every one, so one that Find doesn't give is forgotten.
func (FailedJobs[U]) Exists(ctx context.Context, key string) (bool, error) {
	ctx, jobs := failedJobs(ctx)
	if jobs == nil {
		return false, nil
	}
	count, err := jobs.Where("job_id", "=", key).Count(ctx)

	return count > 0, err
}

// Delete forgets the failed job whose ID is key.
func (FailedJobs[U]) Delete(ctx context.Context, key string, _ *U) error {
	_, err := queue.From(ctx).Failed().Forget(ctx, queue.JobID(key))

	return err
}

// RetryJob queues a failed job again on its own connection and queue.
type RetryJob[U User] struct{}

// Definition labels the action.
func (RetryJob[U]) Definition(d *action.Definition[FailedJob, struct{}]) *action.Definition[FailedJob, struct{}] {
	return d.Label("Retry").
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("The job runs again on its own queue, with all its tries.")
}

// Authorize lets the users who change the queued work retry the job.
func (RetryJob[U]) Authorize(ctx context.Context, user *U, _ *FailedJob) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the job, unless another dispatch holds its unique lock.
func (RetryJob[U]) Handle(ctx context.Context, job *FailedJob, _ *U, _ struct{}) (*action.Result, error) {
	switch err := retryJob(ctx, job); {
	case errors.Is(err, errGone):
		return action.Danger(lang.Get(ctx, "The job is gone: it was retried or forgotten.")), nil
	case errors.Is(err, errKept):
		return action.Danger(lang.Get(ctx, "The job wasn't queued again. Another dispatch may hold its unique lock, and the log has the error.")), nil
	case err != nil:
		return nil, err
	}

	return action.Success(lang.Get(ctx, "The job is queued again.")), nil
}

var (
	errGone = errors.New("operations: the failed job is gone")
	errKept = errors.New("operations: the failed job wasn't queued again")
)

func retryJob(ctx context.Context, job *FailedJob) error {
	failed, ok, err := queue.From(ctx).Failed().Find(ctx, queue.JobID(job.JobID))
	if err != nil {
		return err
	}
	if !ok {
		return errGone
	}
	if err := queue.Retry(ctx, failed); err != nil {
		slog.ErrorContext(ctx, "operations: a failed job wasn't queued again", "job", failed.Name(), "id", job.JobID, "error", err)

		return errKept
	}

	return nil
}

// RetryJobs queues the selected failed jobs again, as after an outage.
type RetryJobs[U User] struct{}

// Definition labels the action.
func (RetryJobs[U]) Definition(d *action.Definition[FailedJob, struct{}]) *action.Definition[FailedJob, struct{}] {
	return d.Label("Retry").
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("Each job runs again on its own queue, with all its tries.")
}

// Authorize lets the users who change the queued work retry the jobs.
func (RetryJobs[U]) Authorize(ctx context.Context, user *U, _ *FailedJob) error {
	return Manage[U]()(ctx, user)
}

// Handle queues one of the jobs. One that can't be queued leaves the others
// to theirs.
func (RetryJobs[U]) Handle(ctx context.Context, job *FailedJob, _ *U, _ struct{}) error {
	err := retryJob(ctx, job)
	switch {
	case errors.Is(err, errGone):
		return action.Skip(lang.Get(ctx, "Retried or forgotten already"))
	case errors.Is(err, errKept):
		return action.Fail(lang.Get(ctx, "Not queued again. The log has the error."))
	}

	return err
}

func failedJobsResource[U User](viewAny ability.Ability[U]) *halogen.StoreResource[FailedJob, U] {
	retry := func() *action.RecordAction[FailedJob, U, struct{}] { return action.NewRecordAction(RetryJob[U]{}) }

	return halogen.NewStoreResource(FailedJobs[U]{}, func(j *FailedJob) *string { return &j.JobID }).
		Policy(policy[FailedJob](viewAny)).
		ModelLabel("failed job").
		PluralModelLabel("failed jobs").
		NavigationLabel("Failed jobs").
		NavigationIcon(schema.IconCircleX).
		NavigationSort(2).
		NavigationBadgeFunc(failedJobsBadge[U]).
		RecordTitleAttribute(func(j *FailedJob) **string { return &j.Job }).
		WithoutCreatePage().
		WithoutEditPage().
		Table(func(j *FailedJob) *table.Table {
			return table.New(
				table.NewTextColumn(&j.Job).Label("Job").Placeholder("Unknown"),
				table.NewTextColumn(&j.Queue).Label("Queue").Badge().Searchable(),
				table.NewTextColumn(&j.Connection).Label("Connection"),
				table.NewTextColumn(&j.FailedAt).Label("Failed at").Since().DateTimeTooltip().Sortable(),
			).
				DefaultSort(&j.FailedAt, table.SortDirectionDesc).
				SearchPlaceholder("Search queues and errors").
				EmptyStateHeading("No failed jobs").
				EmptyStateDescription("A job comes here once it has used up its tries.").
				EmptyStateIcon(schema.IconCircleCheck).
				Paginated(25, 50, 100)
		}).
		Infolist(func(j *FailedJob) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&j.Job).Label("Job").Placeholder("Unknown"),
				entries.NewTextEntry(&j.Queue).Label("Queue"),
				entries.NewTextEntry(&j.Connection).Label("Connection"),
				entries.NewTextEntry(&j.FailedAt).Label("Failed at").DateTime(),
				entries.NewTextEntry(&j.Error).Label("Error").ColumnSpanFull(),
			)
		}).
		RecordActions(action.NewViewAction(), retry(), action.NewDeleteAction()).
		// After an outage, hundreds of jobs fail at once, and those that aren't
		// worth running again go together.
		ToolbarActions(action.NewBulkAction(RetryJobs[U]{}), action.NewDeleteBulkAction()).
		ViewHeaderActions(retry(), action.NewDeleteAction())
}

func failedJobsBadge[U User](ctx context.Context, _ *U) (*schema.NavigationBadge, error) {
	ctx, jobs := failedJobs(ctx)
	if jobs == nil {
		return nil, nil
	}
	count, err := jobs.Count(ctx)
	if err != nil || count == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: strconv.Itoa(count), Color: schema.ColorDanger}, nil
}
