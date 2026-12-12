package halogentest

import (
	"context"
	"slices"
	"testing"

	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen/activitylog"
)

// ActivityReader reads the activity of one record before projection.
type ActivityReader interface {
	Entries(context.Context, string, string, any) ([]activitylog.Entry, error)
}

// AssertActivityLogged checks for a matching entry and returns it.
func AssertActivityLogged(t testing.TB, ctx context.Context, log ActivityReader, panel, slug string, key any, match func(activitylog.Entry) bool) activitylog.Entry {
	t.Helper()
	entries, err := log.Entries(ctx, panel, slug, key)
	if err != nil {
		t.Fatal(err)
	}
	if i := slices.IndexFunc(entries, match); i >= 0 {
		return entries[i]
	}
	t.Fatalf("no matching activity for %s/%s/%v in %d entries", panel, slug, key, len(entries))
	return activitylog.Entry{}
}

// AssertActivityNotLogged checks that a record's timeline is empty.
func AssertActivityNotLogged(t testing.TB, ctx context.Context, log ActivityReader, panel, slug string, key any) {
	t.Helper()
	entries, err := log.Entries(ctx, panel, slug, key)
	if err != nil {
		t.Fatal(err)
	}
	if len(entries) > 0 {
		t.Fatalf("unexpected %s activity for %s/%s/%v", entries[0].Event, panel, slug, key)
	}
}

// AssertActivityQueued returns the job that will write a matching entry,
// for the application's test to run through its queue fake.
func AssertActivityQueued[J any](t testing.TB, queue *queuetest.Fake, match func(J) bool) J {
	t.Helper()
	for _, job := range queue.Pushed[J]() {
		if match(job.Job) {
			return job.Job
		}
	}
	t.Fatalf("no matching activity job of type %T", *new(J))
	return *new(J)
}
