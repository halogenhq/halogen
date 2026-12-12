package halogen

import (
	"strconv"
	"testing"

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
