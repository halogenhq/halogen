package halogentest

import (
	"bytes"
	"context"
	"encoding/csv"
	"errors"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/internal/names"
)

// ExportChoice is what the export's dialog sends: the list's query string,
// such as search=ann&sort=-created_at, the columns and the format that the
// user chose, and the route keys of the selected records, or, with every
// matching record selected, of those deselected since. Columns left nil
// export those that the dialog starts with checked, and an empty list none.
// Options is the input of the export's options, as
// ReportOptions{Masked: true}, or a map of what a dialog can't send.
type ExportChoice struct {
	Query   string   `json:"query,omitzero"`
	Columns []string `json:"columns,omitzero"`
	Format  string   `json:"format,omitzero"`
	Keys    []string `json:"keys,omitzero"`
	Except  []string `json:"except,omitzero"`
	Options any      `json:"options,omitzero"`
}

// Export starts an export of the resource whose list is at resource, such as
// /admin/forge/posts, with choice, as the export's dialog does. A streamed
// export follows its signed link to the file; a queued one goes back to the
// list.
func Export(browser *webtest.Client, resource string, choice ExportChoice) *webtest.Response {
	return browser.PostJSON(resource+"/exports", choice)
}

// ExportRows exports the list at resource with choice, as Export does, and
// returns the rows of the CSV file that it streams, its header first:
//
//	rows := halogentest.ExportRows(t, editor, "/admin/forge/posts", halogentest.ExportChoice{Columns: []string{"title"}})
func ExportRows(t testing.TB, browser *webtest.Client, resource string, choice ExportChoice) [][]string {
	t.Helper()
	response := Export(browser, resource, choice).AssertOK()

	return ReadCSV(t, []byte(response.Body))
}

// ReadCSV returns the rows of a CSV file that an export or an import wrote,
// without its byte order mark.
func ReadCSV(t testing.TB, file []byte) [][]string {
	t.Helper()
	rows, err := csv.NewReader(bytes.NewReader(bytes.TrimPrefix(file, []byte("\ufeff")))).ReadAll()
	if err != nil {
		t.Fatalf("halogentest: reading the CSV file: %v", err)
	}

	return rows
}

// QueuedExportPlan returns the plan of the export of the resource whose slug
// is slug that fake recorded, which client.Attempt runs: it freezes the
// keys of the records in ranges and queues the batch of their jobs, which
// AssertExportQueued then finds.
func QueuedExportPlan(t testing.TB, fake *queuetest.Fake, slug string) queue.Job {
	t.Helper()

	return queuedTransfer(t, fake, "halogen.exports.plan:", slug, "no export of %s was queued")
}

// QueuedExportFinish returns the job that finishes the export of the
// resource whose slug is slug, which fake recorded once RunBatchThen or
// RunBatchCatch ran its batch's callback, and which client.Attempt runs: it
// writes the file and sends its link, or, after RunBatchCatch, deletes what
// the export wrote and tells the user that it failed.
func QueuedExportFinish(t testing.TB, fake *queuetest.Fake, slug string) queue.Job {
	t.Helper()

	return queuedTransfer(t, fake, "halogen.exports.finish:", slug, "no export of %s was finished: run its batch's callback with RunBatchThen or RunBatchCatch")
}

func queuedTransfer(t testing.TB, fake *queuetest.Fake, prefix, slug, missing string) queue.Job {
	t.Helper()
	pushed := fake.Pushed[queue.Job]()
	for _, job := range slices.Backward(pushed) {
		if transfer, ok := job.Job.(transferJob); ok && strings.HasPrefix(transfer.JobName(), prefix) && transfer.Resource() == slug {
			return job.Job
		}
	}
	t.Fatalf("halogentest: "+missing, slug)

	return nil
}

// AssertExportQueued fails the test unless fake recorded the batch of a
// queued export of the resource whose slug is slug, or of its relation
// manager in venues.meetups, with a job for each of ranges ranges of its
// keys, and returns it: client.Attempt runs each of its Jobs, RunBatchThen
// then queues the job that QueuedExportFinish returns, which writes the
// file.
func AssertExportQueued(t testing.TB, fake *queuetest.Fake, slug string, ranges int) queue.Batched {
	t.Helper()
	for _, batch := range fake.Batches() {
		if batch.Name != names.Stored("halogen.export."+slug) {
			continue
		}
		if len(batch.Jobs) != ranges {
			t.Fatalf("halogentest: the export of %s was queued in %d ranges, not %d", slug, len(batch.Jobs), ranges)
		}
		return batch
	}
	t.Fatalf("halogentest: no export of %s was batched", slug)

	return queue.Batched{}
}

// RunBatchThen runs the Then callbacks of batch on ctx, such as the
// client's, as the queue runs them once each of its jobs succeeded. An
// export's callback queues the job that finishes it, which
// QueuedExportFinish returns.
func RunBatchThen(t testing.TB, ctx context.Context, batch queue.Batched) {
	t.Helper()
	for _, callback := range batch.Then {
		then, ok := callback.(interface{ Then(context.Context) error })
		if !ok {
			t.Fatalf("halogentest: the batch's Then callback %T has no Then method", callback)
		}
		if err := then.Then(ctx); err != nil {
			t.Fatalf("halogentest: the batch's Then callback: %v", err)
		}
	}
}

// RunBatchCatch runs the Catch callbacks of batch on ctx with err, as the
// queue runs them once one of its jobs failed for good. An export's
// callback queues the job that deletes what it wrote and tells the user,
// which QueuedExportFinish returns.
func RunBatchCatch(t testing.TB, ctx context.Context, batch queue.Batched, err error) {
	t.Helper()
	if err == nil {
		err = errors.New("halogentest: a job of the batch failed")
	}
	for _, callback := range batch.Catch {
		catch, ok := callback.(interface {
			Catch(context.Context, error) error
		})
		if !ok {
			t.Fatalf("halogentest: the batch's Catch callback %T has no Catch method", callback)
		}
		if err := catch.Catch(ctx, err); err != nil {
			t.Fatalf("halogentest: the batch's Catch callback: %v", err)
		}
	}
}

type transferJob interface {
	JobName() string
	Resource() string
}
