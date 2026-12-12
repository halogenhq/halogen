package halogentest

import (
	"net/url"
	"testing"

	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"
)

// Import starts an import into the resource whose list is at resource,
// such as /admin/forge/subscribers, of file, named name, as the import's
// dialog sends it: mapping maps a column of the import to the header of
// the file's column that it reads, and the import guesses the header of
// each column that it leaves out.
//
//	halogentest.Import(moderator, "/admin/forge/subscribers", "sheet.csv", []byte("Email,First name\r\nann@example.com,Ann\r\n"), nil)
func Import(browser *webtest.Client, resource, name string, file []byte, mapping map[string]string) *webtest.Response {
	fields := url.Values{}
	for column, header := range mapping {
		fields.Set("mapping["+column+"]", header)
	}

	return browser.Upload(resource+"/imports", fields, webtest.File{Field: "file", Name: name, Content: file})
}

// AssertImportQueued fails the test unless fake recorded the batch of an
// import into the resource whose slug is slug, with a job for each of
// chunks chunks of its rows, and returns it: client.Attempt runs each of its
// Jobs, and RunBatchThen tells the user what was written.
func AssertImportQueued(t testing.TB, fake *queuetest.Fake, slug string, chunks int) queue.Batched {
	t.Helper()
	for _, batch := range fake.Batches() {
		if batch.Name != "halogen.import."+slug {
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
