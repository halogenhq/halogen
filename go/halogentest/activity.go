package halogentest

import (
	"context"
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/names"
)

const activityChunk = 100

// AssertActivityLogged checks that log holds an entry that match accepts of
// the record whose key is key, in the resource slug of the panel at panel,
// and returns the newest. It reads the changes as the write's event carried
// them, before a reader's access narrows them.
func AssertActivityLogged[U auth.Authenticatable](t testing.TB, ctx context.Context, log halogen.ActivityLogStore[U], panel, slug string, key any, match func(halogen.StoredActivity[U]) bool) halogen.StoredActivity[U] {
	t.Helper()
	entries := recordActivity(t, ctx, log, panel, slug, key)
	i := slices.IndexFunc(entries, match)
	if i < 0 {
		t.Fatalf("no matching activity for %s/%s/%v in %d entries", panel, slug, key, len(entries))
	}

	return entries[i]
}

// AssertActivityNotLogged checks that a record's timeline is empty.
func AssertActivityNotLogged[U auth.Authenticatable](t testing.TB, ctx context.Context, log halogen.ActivityLogStore[U], panel, slug string, key any) {
	t.Helper()
	if entries := recordActivity(t, ctx, log, panel, slug, key); len(entries) > 0 {
		t.Fatalf("unexpected %s activity for %s/%s/%v", entries[0].Event, panel, slug, key)
	}
}

func recordActivity[U auth.Authenticatable](t testing.TB, ctx context.Context, log halogen.ActivityLogStore[U], panel, slug string, key any) []halogen.StoredActivity[U] {
	t.Helper()
	query := halogen.ActivityQuery{Panel: panel, Resources: []string{names.RegisteredSlug(slug)}, RecordKey: fmt.Sprint(key), Limit: activityChunk}
	var entries []halogen.StoredActivity[U]
	for {
		chunk, err := log.List(ctx, query)
		if err != nil {
			t.Fatal(err)
		}
		entries = append(entries, chunk...)
		if len(chunk) < query.Limit {
			return entries
		}
		query.Before = chunk[len(chunk)-1].ID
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
