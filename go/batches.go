package operations

import (
	"context"
	"log/slog"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// BatchState is how far a batch has come.
type BatchState string

// The states of a batch. A batch is Failing while a job that failed for good
// hasn't succeeded on a retry, finished or not.
const (
	BatchStateRunning   BatchState = "running"
	BatchStateFinished  BatchState = "finished"
	BatchStateFailing   BatchState = "failing"
	BatchStateCancelled BatchState = "cancelled"
)

func batchStateLabels() []i18n.ValueLabel {
	return []i18n.ValueLabel{
		table.ValueLabel(BatchStateRunning, Catalog.Label(textBatchesRunning)),
		table.ValueLabel(BatchStateFinished, Catalog.Label(textBatchesFinished)),
		table.ValueLabel(BatchStateFailing, Catalog.Label(textBatchesFailing)),
		table.ValueLabel(BatchStateCancelled, Catalog.Label(textBatchesCancelled)),
	}
}

var batchStateColors = []schema.ValueColor{
	table.ValueColor(BatchStateRunning, schema.ColorInfo),
	table.ValueColor(BatchStateFinished, schema.ColorSuccess),
	table.ValueColor(BatchStateFailing, schema.ColorDanger),
	table.ValueColor(BatchStateCancelled, schema.ColorGray),
}

// Batch is a batch of queued jobs, as it was read.
type Batch struct {
	ID    string     `json:"id"`
	Name  *string    `json:"name"`
	State BatchState `json:"state"`
	// Progress is the percentage of the jobs that succeeded or were skipped,
	// as Laravel computes it.
	Progress   int        `json:"progress"`
	TotalJobs  int        `json:"total_jobs"`
	FailedJobs int        `json:"failed_jobs"`
	CreatedAt  time.Time  `json:"created_at"`
	FinishedAt *time.Time `json:"finished_at"`
}

func batchOf(found *queue.Batch) Batch {
	batch := Batch{
		ID: string(found.ID), Name: textOf(found.Name), State: BatchStateRunning, Progress: found.Progress(),
		TotalJobs: found.TotalJobs, FailedJobs: found.FailedJobs, CreatedAt: found.CreatedAt, FinishedAt: found.FinishedAt,
	}
	// A batch that lets its jobs fail may finish with failed jobs, which still
	// wait for a retry.
	switch {
	case found.Cancelled():
		batch.State = BatchStateCancelled
	case found.FailedJobs > 0:
		batch.State = BatchStateFailing
	case found.Finished():
		batch.State = BatchStateFinished
	}

	return batch
}

type batchRecord struct {
	ID          string
	Name        *string
	TotalJobs   int
	PendingJobs int
	FailedJobs  int
	CreatedAt   time.Time
	CancelledAt *time.Time
	FinishedAt  *time.Time
}

// A listed batch, read from its row, as FindBatch reads one.
func (r batchRecord) batch() Batch {
	var name string
	if r.Name != nil {
		name = *r.Name
	}

	return batchOf(&queue.Batch{
		ID: queue.BatchID(r.ID), Name: name, TotalJobs: r.TotalJobs, PendingJobs: r.PendingJobs, FailedJobs: r.FailedJobs,
		CreatedAt: r.CreatedAt, CancelledAt: r.CancelledAt, FinishedAt: r.FinishedAt,
	})
}

// Batches lists and reads the batches of queued jobs, newest first.
type Batches[U User] struct{}

// The table that the application's queue configuration names, on its
// connection.
func batches(ctx context.Context) (context.Context, *db.Query) {
	stored := config.From(ctx).Queue.Batches
	if stored.Connection != "" {
		ctx = db.Connection(ctx, stored.Connection)
	}

	return ctx, db.Table(stored.Table)
}

// Capabilities returns the columns that the list sorts by, and that it
// searches.
func (Batches[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id", "created_at"}, Searchable: true}
}

// Records returns the page of batches that query asks for.
func (Batches[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[Batch], error) {
	var page halogen.SourcePage[Batch]
	ctx, rows := batches(ctx)
	if query.Search != "" {
		rows = rows.WhereContains("name", query.Search)
	}
	total, err := rows.Count(ctx)
	if err != nil {
		return page, err
	}
	records, err := sorted(rows, query).Get[batchRecord](ctx)
	if err != nil {
		return page, err
	}
	page.Total = new(total)
	for _, record := range records {
		page.Rows = append(page.Rows, record.batch())
	}

	return page, nil
}

// Find returns the batch whose ID is key, or nil.
func (Batches[U]) Find(ctx context.Context, key string, _ *U) (*Batch, error) {
	found, ok, err := queue.FindBatch(ctx, queue.BatchID(key))
	if err != nil || !ok {
		return nil, err
	}

	return new(batchOf(found)), nil
}

// Exists reports whether a batch's ID is key. Whoever may list the batches
// finds every one, so one that Find doesn't give is pruned.
func (Batches[U]) Exists(ctx context.Context, key string) (bool, error) {
	ctx, rows := batches(ctx)
	count, err := rows.Where("id", "=", key).Count(ctx)

	return count > 0, err
}

// CancelBatch cancels a batch: its jobs that haven't run are skipped.
type CancelBatch[U User] struct{}

// Definition labels the action.
func (CancelBatch[U]) Definition(d *action.Definition[Batch, struct{}]) *action.Definition[Batch, struct{}] {
	return d.Label(Catalog.Label(textActionsCancel)).
		Icon(schema.IconBan).
		Color(schema.ColorDanger).
		Destructive().
		RequiresConfirmation().
		ModalDescription(Catalog.Label(textBatchesCancelDescription)).
		VisibleFunc(func(b *Batch) bool { return b.State == BatchStateRunning || b.State == BatchStateFailing })
}

// Authorize lets the users who change the queued work cancel the batch.
func (CancelBatch[U]) Authorize(ctx context.Context, user *U, _ *Batch) error {
	return Manage[U]()(ctx, user)
}

// Handle cancels the batch.
func (CancelBatch[U]) Handle(ctx context.Context, batch *Batch, _ *U, _ struct{}) (*action.Result, error) {
	if err := queue.CancelBatch(ctx, queue.BatchID(batch.ID)); err != nil {
		return nil, err
	}
	batch.State = BatchStateCancelled

	return action.Success(Catalog.Message(ctx, textBatchesCancelDone)), nil
}

// RetryBatch queues a batch's failed jobs again.
type RetryBatch[U User] struct{}

// Definition labels the action.
func (RetryBatch[U]) Definition(d *action.Definition[Batch, struct{}]) *action.Definition[Batch, struct{}] {
	return d.Label(Catalog.Label(textBatchesRetryLabel)).
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription(Catalog.Label(textBatchesRetryDescription)).
		VisibleFunc(func(b *Batch) bool { return b.FailedJobs > 0 && b.State != BatchStateCancelled })
}

// Authorize lets the users who change the queued work retry the jobs.
func (RetryBatch[U]) Authorize(ctx context.Context, user *U, _ *Batch) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the jobs, up to the first that can't be.
func (RetryBatch[U]) Handle(ctx context.Context, batch *Batch, _ *U, _ struct{}) (*action.Result, error) {
	retried, err := queue.RetryBatch(ctx, queue.BatchID(batch.ID))
	if err != nil {
		slog.ErrorContext(ctx, "operations: a batch's failed jobs weren't all queued again", "batch", batch.ID, "queued", retried, "error", err)

		return action.Danger(Catalog.Message(ctx, textBatchesRetryRefused)), nil
	}
	if retried == 0 {
		return action.Danger(Catalog.Message(ctx, textBatchesRetryNone)), nil
	}

	return action.Success(Catalog.MessageCount(ctx, textBatchesRetryDone, retried, nil)), nil
}

func batchesResource[U User](viewAny ability.Ability[U]) *halogen.StoreResource[Batch, U] {
	cancel := func() *action.RecordAction[Batch, U, struct{}] { return action.NewRecordAction(CancelBatch[U]{}) }
	retry := func() *action.RecordAction[Batch, U, struct{}] { return action.NewRecordAction(RetryBatch[U]{}) }

	return halogen.NewStoreResource(Batches[U]{}, func(b *Batch) *string { return &b.ID }).
		Policy(policy[Batch](viewAny)).
		ModelLabel(Catalog.Label(textBatchesModel)).
		PluralModelLabel(Catalog.Label(textBatchesModels)).
		NavigationLabel(Catalog.Label(textBatchesNavigation)).
		NavigationIcon(schema.IconBoxes).
		NavigationSort(3).
		RecordTitleAttribute(func(b *Batch) **string { return &b.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		Table(func(b *Batch) *table.Table {
			return table.New(
				table.NewTextColumn(&b.Name).Label(Catalog.Label(textBatchesName)).Placeholder(Catalog.Label(textBatchesUnnamed)).Searchable(),
				table.NewTextColumn(&b.State).Label(Catalog.Label(textBatchesState)).Badge().
					Labels(batchStateLabels()...).Colors(batchStateColors...),
				table.NewTextColumn(&b.Progress).Label(Catalog.Label(textBatchesProgress)).Suffix(Catalog.Label(textUnitsPercent)),
				table.NewTextColumn(&b.TotalJobs).Label(Catalog.Label(textBatchesJobs)),
				table.NewTextColumn(&b.FailedJobs).Label(Catalog.Label(textBatchesFailed)),
				table.NewTextColumn(&b.CreatedAt).Label(Catalog.Label(textBatchesDispatched)).Since().DateTimeTooltip().Sortable(),
			).
				DefaultSort(&b.CreatedAt, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading(Catalog.Label(textBatchesEmptyHeading)).
				EmptyStateIcon(schema.IconBoxes).
				Paginated(25, 50, 100)
		}).
		Infolist(func(b *Batch) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&b.Name).Label(Catalog.Label(textBatchesName)).Placeholder(Catalog.Label(textBatchesUnnamed)),
				entries.NewTextEntry(&b.State).Label(Catalog.Label(textBatchesState)).Badge().
					Labels(batchStateLabels()...).Colors(batchStateColors...),
				entries.NewTextEntry(&b.Progress).Label(Catalog.Label(textBatchesProgress)).Suffix(Catalog.Label(textUnitsPercent)),
				entries.NewTextEntry(&b.TotalJobs).Label(Catalog.Label(textBatchesJobs)),
				entries.NewTextEntry(&b.FailedJobs).Label(Catalog.Label(textBatchesFailed)),
				entries.NewTextEntry(&b.CreatedAt).Label(Catalog.Label(textBatchesDispatched)).DateTime(),
				entries.NewTextEntry(&b.FinishedAt).Label(Catalog.Label(textBatchesFinishedAt)).DateTime().
					Placeholder(Catalog.Label(textPlaceholdersNotYet)),
			)
		}).
		RecordActions(action.NewViewAction(), retry(), cancel()).
		ToolbarActions().
		ViewHeaderActions(retry(), cancel())
}
