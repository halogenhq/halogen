package halogentest

import (
	"context"
	"encoding/json/v2"
	"net/url"
	"slices"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/testhook"
)

// Import starts an import into the resource whose list is at resource,
// such as /admin/forge/subscribers, of file, named name, as the import's
// dialog sends it: mapping maps a column of the import to the header of
// the file's column that it reads, and the import guesses the header of
// each column that it leaves out.
//
//	halogentest.Import(moderator, "/admin/forge/subscribers", "sheet.csv", []byte("Email,First name\r\nann@example.com,Ann\r\n"), nil)
func Import(browser *webtest.Client, resource, name string, file []byte, mapping map[string]string) *webtest.Response {
	return upload(browser, resource, name, file, mapping, url.Values{})
}

// ImportWith starts an import as Import does, with options, the input of the
// import's options that the dialog asks for, as SignUpOptions{Confirm: true}.
func ImportWith(t testing.TB, browser *webtest.Client, resource, name string, file []byte, mapping map[string]string, options any) *webtest.Response {
	t.Helper()
	encoded, err := json.Marshal(options)
	if err != nil {
		t.Fatalf("halogentest: the import's options: %v", err)
	}

	return upload(browser, resource, name, file, mapping, url.Values{"options": {string(encoded)}})
}

func upload(browser *webtest.Client, resource, name string, file []byte, mapping map[string]string, fields url.Values) *webtest.Response {
	for column, header := range mapping {
		fields.Set("mapping["+column+"]", header)
	}

	return browser.Upload(resource+"/imports", fields, webtest.File{Field: "file", Name: name, Content: file})
}

// AssertImportQueued fails the test unless fake recorded a batch of the
// chunks of an import's rows into the resource whose slug is slug, with a
// job for each of chunks chunks, and returns the last one: client.Attempt
// runs each of its Jobs, and RunBatchFinally resumes the import's workflow,
// which RunImportWorkflow runs. A batch holds ten chunks at most, and the
// run queues the next once it has written the last.
func AssertImportQueued(t testing.TB, fake *queuetest.Fake, slug string, chunks int) queue.Batched {
	t.Helper()
	for _, batch := range slices.Backward(fake.Batches()) {
		if batch.Name != names.Stored("halogen.import."+slug) {
			continue
		}
		if len(batch.Jobs) != chunks {
			t.Fatalf("halogentest: the import into %s was queued in %d chunks, not %d", slug, len(batch.Jobs), chunks)
		}
		return batch
	}
	t.Fatalf("halogentest: no import into %s was batched", slug)

	return queue.Batched{}
}

// ImportOutcome is what an import did with a row that ImportRow wrote:
// ImportOutcomeImported, or ImportOutcomeFailed with why.
type ImportOutcome struct {
	failed bool
	reason string
}

// ImportOutcomeImported is a row that created a record, or updated the one
// that it resolves to.
func ImportOutcomeImported() ImportOutcome { return ImportOutcome{} }

// ImportOutcomeFailed is a row that the import didn't write, for reason, as
// the file of failed rows gives it: the messages of its fields' validation,
// or a client error's message, such as a policy's denial.
func ImportOutcomeFailed(reason string) ImportOutcome {
	return ImportOutcome{failed: true, reason: reason}
}

// String returns "imported", or "failed: " and why.
func (o ImportOutcome) String() string {
	if o.failed {
		return "failed: " + o.reason
	}

	return "imported"
}

// ImportRow writes one row of the import into the resource whose slug is
// resource as user, as a job of the import's batch writes it, without a
// file, a queue or a notification, in the panel whose ID is panel and
// under the tenant whose route key is tenant, "" in a panel without
// tenants: row holds the file's headers with the row's cells, and mapping
// the header that each of the import's columns reads, the import guessing
// those that it leaves out. ctx is the application's, such as the test
// client's Context.
//
//	outcome, err := halogentest.ImportRow(t, ctx, "admin", "forge", "subscribers", moderator, [][2]string{{"Email", "not an address"}}, nil)
//
// It fails as the import's request does: with a 404 when the resource has
// no import, a 403 when user may not import its records or use the panel,
// and a 422 when the row lacks a column that the import requires. A server
// error of the write fails too, rather than becoming the failed row's
// reason, so that the test shows its cause.
func ImportRow[U auth.Authenticatable](t testing.TB, ctx context.Context, panel, tenant, resource string, user *U, row [][2]string, mapping map[string]string) (ImportOutcome, error) {
	t.Helper()

	return ImportRowWith(t, ctx, panel, tenant, resource, user, row, mapping, nil)
}

// ImportRowWith writes one row as ImportRow does, with options, the input of
// the import's options that the dialog asks for.
func ImportRowWith[U auth.Authenticatable](t testing.TB, ctx context.Context, panel, tenant, resource string, user *U, row [][2]string, mapping map[string]string, options any) (ImportOutcome, error) {
	t.Helper()
	headers, cells := make([]string, len(row)), make([]string, len(row))
	for i, cell := range row {
		headers[i], cells[i] = cell[0], cell[1]
	}
	imported, reason, err := testhook.ImportRow(ctx, panel, tenant, resource, user, headers, cells, mapping, options)
	switch {
	case err != nil:
		return ImportOutcome{}, err
	case imported:
		return ImportOutcomeImported(), nil
	}

	return ImportOutcomeFailed(reason), nil
}
