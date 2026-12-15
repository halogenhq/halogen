package halogen

import (
	"context"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/bind"
)

func TestAQueuedRunSplitsItsSelectionIntoJobsOfAHundredButAnAtomicOnesNot(t *testing.T) {
	keys := make([]string, 250)
	for i := range keys {
		keys[i] = strconv.Itoa(i + 1)
	}
	for _, c := range []struct {
		atomic bool
		jobs   []int
	}{
		{false, []int{100, 100, 50}},
		// A record past the first 100 that fails rolls back the records
		// before it only when they run in the same job.
		{true, []int{250}},
	} {
		run := queuedRun{Kind: queuedBulk, Keys: keys, Chunk: chunkOf(&bind.Action{Atomic: c.atomic}, len(keys))}
		if run.chunks() != len(c.jobs) {
			t.Fatalf("an atomic (%v) run of 250 records takes %d jobs, not %d", c.atomic, run.chunks(), len(c.jobs))
		}
		for chunk, want := range c.jobs {
			if got := len(run.part(chunk).Keys); got != want {
				t.Errorf("job %d of an atomic (%v) run runs on %d records, not %d", chunk, c.atomic, got, want)
			}
		}
	}
	if run := (queuedRun{Chunk: chunkOf(&bind.Action{Atomic: true}, 0)}); run.Chunk != 1 {
		t.Errorf("an atomic run of no records chunks by %d", run.Chunk)
	}
}

func TestAnImportsWorkFilesNameItAndNoOtherFileDoes(t *testing.T) {
	directory := origin{Panel: "admin", Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "7"}.directory()
	im := queuedImport{ID: "01KCB4Q4ZQ0000000000000000", Origin: origin{Panel: "admin", Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "7"}}
	for _, file := range []string{im.chunkFile(0), im.resultFile(12)} {
		if id, ok := importOfWorkFile(file); !ok || id != im.ID {
			t.Errorf("the work file %s names the import %q, %v", file, id, ok)
		}
	}
	// A relation manager's import works in its own directory.
	managed := im
	managed.Origin.Record, managed.Origin.Relation = "12", "subscribers"
	if id, ok := importOfWorkFile(managed.chunkFile(1)); !ok || id != im.ID {
		t.Errorf("a manager's work file names the import %q, %v", id, ok)
	}
	for _, file := range []string{
		importFailuresFile(im.Origin, im.ID),
		directory + "/01KCB4Q4ZQ0000000000000000.csv",
		directory + "/imports/not-an-import/000000.json",
		// A resource whose slug is imports exports into a directory of
		// that name.
		origin{Panel: "admin", Resource: "imports", Owner: "7"}.directory() + "/01KCB4Q4ZQ0000000000000000.csv",
	} {
		if id, ok := importOfWorkFile(file); ok {
			t.Errorf("%s names the import %s", file, id)
		}
	}
}

func TestAQueuedBulkRunsToastKeepsTheActionsTitles(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
	if problems := panel.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	action := &bind.Action{SuccessTitle: "Every reader got the email", FailureTitle: "Not every reader got the email"}
	run := &queuedRun{Kind: queuedBulk, Label: "Email the readers", Keys: []string{"1", "2"}, Chunk: chunkOf(action, 2), SuccessTitle: action.SuccessTitle, FailureTitle: action.FailureTitle}

	// A cancelled run attempted none of its records.
	toast, err := panel.finishRun(client.Context(), run, true)
	if err != nil {
		t.Fatal(err)
	}
	if toast.toast.Title != "Not every reader got the email" {
		t.Errorf("the run's toast is titled %q", toast.toast.Title)
	}
}
