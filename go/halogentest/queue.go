package halogentest

import (
	"context"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/workflowtest"

	"halogenhq.dev/halogen/schema"
)

// actionBatchPrefix starts the name of each queued action's batch:
// halogen.action.{resource}.{action}, or
// halogen.action.{resource}.{relation}.{action} for a relation manager's.
const actionBatchPrefix = "halogen.action."

// AssertActionQueued fails the test unless fake recorded the batch of a run
// of the action named action, such as unsubscribe-selected, on the resource
// whose slug is slug or on one of its relation managers, and returns the
// last such batch.
//
//	queue := queuetest.New(client)
//	halogentest.CallBulkAction(t, editor, "/admin/forge/subscribers", "unsubscribe-selected", keys, nil)
//	halogentest.AssertActionQueued(t, queue, "subscribers", "unsubscribe-selected")
func AssertActionQueued(t testing.TB, fake *queuetest.Fake, slug, action string) queue.Batched {
	t.Helper()
	for _, batch := range slices.Backward(fake.Batches()) {
		if strings.HasPrefix(batch.Name, actionBatchPrefix+slug+".") && strings.HasSuffix(batch.Name, "."+action) {
			return batch
		}
	}
	t.Fatalf("halogentest: no run of the %s action of %s was queued; queued %v", action, slug, actionBatches(fake))

	return queue.Batched{}
}

// AssertBulkBatch fails the test unless fake recorded a queued action's
// batch of jobs jobs: one for each chunk of at most 100 selected records of
// a bulk action, or one for a collection, atomic or record action.
func AssertBulkBatch(t testing.TB, fake *queuetest.Fake, jobs int) {
	t.Helper()
	for _, batch := range fake.Batches() {
		if strings.HasPrefix(batch.Name, actionBatchPrefix) && len(batch.Jobs) == jobs {
			return
		}
	}
	t.Fatalf("halogentest: no queued action's run of %d job(s) was queued; queued %v", jobs, actionBatches(fake))
}

// AssertQueuedOutcome checks a record after the jobs run and before the finishing job.
func AssertQueuedOutcome(t testing.TB, ctx context.Context, batch queue.Batched, key any, want schema.Outcome) {
	t.Helper()
	for _, job := range batch.Jobs {
		source, ok := job.(interface {
			Outcomes(context.Context) ([]schema.RecordOutcome, error)
		})
		if !ok {
			t.Fatalf("halogentest: %T isn't a queued action job", job)
		}
		records, err := source.Outcomes(ctx)
		if err != nil {
			t.Fatal(err)
		}
		for _, record := range records {
			if record.Key == keyText(key) {
				if record.Outcome != want {
					t.Fatalf("halogentest: record %s got %s, want %s", keyText(key), record.Outcome, want)
				}
				return
			}
		}
	}
	t.Fatalf("halogentest: no outcome for record %s in %s", keyText(key), batch.Name)
}

// QueuedRun returns the batch of the run of one of the resource's own
// actions, whose slug is slug, that fake recorded last: client.Attempt runs
// each of its Jobs, as a worker would, with the records or the user's
// access changing between them, and RunBatchFinally then queues the job
// that QueuedRunFinish returns, which tells the user how the run went. A
// run of a relation manager's action is the manager's, which
// QueuedRelationManagerRun finds.
func QueuedRun(t testing.TB, fake *queuetest.Fake, slug string) queue.Batched {
	t.Helper()

	return queuedActionBatch(t, fake, actionBatchPrefix+slug+".", slug)
}

// QueuedRelationManagerRun returns the batch of the run of an action of the
// relation manager of the relation named relation, on a record of the
// resource whose slug is slug, that fake recorded last, as QueuedRun finds
// a resource's.
func QueuedRelationManagerRun(t testing.TB, fake *queuetest.Fake, slug, relation string) queue.Batched {
	t.Helper()

	return queuedActionBatch(t, fake, actionBatchPrefix+slug+"."+relation+".", slug+"'s "+relation+" relation manager")
}

// queuedActionBatch returns the last batch of fake whose name is prefix and
// an action's name.
func queuedActionBatch(t testing.TB, fake *queuetest.Fake, prefix, of string) queue.Batched {
	t.Helper()
	for _, batch := range slices.Backward(fake.Batches()) {
		action, ok := strings.CutPrefix(batch.Name, prefix)
		if ok && action != "" && !strings.Contains(action, ".") {
			return batch
		}
	}
	t.Fatalf("halogentest: no run of an action of %s was queued; queued %v", of, actionBatches(fake))

	return queue.Batched{}
}

// actionBatches returns the name of each queued action's batch that fake
// recorded.
func actionBatches(fake *queuetest.Fake) []string {
	var names []string
	for _, batch := range fake.Batches() {
		if strings.HasPrefix(batch.Name, actionBatchPrefix) {
			names = append(names, batch.Name)
		}
	}

	return names
}

// QueuedRunFinish returns the job that tells the user how the run of an
// action of the resource whose slug is slug went, a relation manager's on
// its records included, which fake recorded once RunBatchFinally ran the
// run's callback, and which client.Attempt runs.
func QueuedRunFinish(t testing.TB, fake *queuetest.Fake, slug string) any {
	t.Helper()

	return queuedTransfer(t, fake, "halogen.actions.queued.finish:", slug, "no run of an action of %s was finished: run its batch's callback with RunBatchFinally")
}

// RunBatchFinally runs the Finally callbacks of batch on ctx, such as the
// client's, as the queue runs them once each of its jobs has run, or, when
// cancelled, once the user cancelled it. A queued action's callback queues
// the job that QueuedRunFinish returns, and an import's resumes its
// workflow's run, which the test then advances.
func RunBatchFinally(t testing.TB, ctx context.Context, batch queue.Batched, cancelled bool) {
	t.Helper()
	now := time.Now()
	ran := &queue.Batch{ID: batch.ID, Name: batch.Name, TotalJobs: len(batch.Jobs), CreatedAt: now, FinishedAt: &now}
	if cancelled {
		ran.CancelledAt = &now
	}
	for _, callback := range batch.Finally {
		var err error
		switch finally := callback.(type) {
		case interface {
			Finally(context.Context, *queue.Batch) error
		}:
			err = finally.Finally(ctx, ran)
		case interface{ Finally(context.Context) error }:
			err = finally.Finally(ctx)
		default:
			t.Fatalf("halogentest: the batch's Finally callback %T has no Finally method", callback)
		}
		if err != nil {
			t.Fatalf("halogentest: the batch's Finally callback: %v", err)
		}
	}
}

// RunImportWorkflow runs, in the test's process, the workflow of the
// import into the resource whose slug is slug that fake recorded last, as a
// worker would, until it finishes or waits for the batch of its chunks
// that it queued: AssertImportQueued finds that batch, client.Attempt runs
// its jobs, RunBatchFinally resumes the run, and the returned run's Advance
// goes on. options, such as workflowtest.WithStep, change how it runs; the
// run claims its batches' tokens from its start, as the import's does.
//
//	queue, workflows := queuetest.New(client), workflowtest.New(client)
//	halogentest.Import(moderator, "/admin/forge/subscribers", "sheet.csv", file, nil)
//	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
//	batch := halogentest.AssertImportQueued(t, queue, "subscribers", 1)
//	for _, job := range batch.Jobs {
//		client.Attempt(job).AssertSucceeded()
//	}
//	halogentest.RunBatchFinally(t, client.Context(), batch, false)
//	run.Advance().AssertCompleted()
func RunImportWorkflow(t testing.TB, client interface{ Context() context.Context }, fake *workflowtest.Fake, slug string, options ...workflowtest.RunOption) *workflowtest.Run {
	t.Helper()
	for _, start := range slices.Backward(fake.Starts()) {
		started, ok := start.Workflow.(importRun)
		if !ok || started.Resource() != slug {
			continue
		}
		var claims []workflowtest.RunOption
		for _, token := range started.Tokens() {
			claims = append(claims, workflowtest.ClaimToken(token))
		}
		return workflowtest.Start(client, start.Workflow, append(claims, options...)...)
	}
	t.Fatalf("halogentest: no import into %s was started", slug)

	return nil
}

// importRun is the workflow of an import.
type importRun interface {
	Resource() string
	Tokens() []string
}
