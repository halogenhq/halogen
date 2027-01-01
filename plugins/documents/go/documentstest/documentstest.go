// Package documentstest asserts over the files that the Documents plugin keeps,
// for the application's tests. Without a browser, print with Spatie's
// FakeDriver.
package documentstest

import (
	"context"
	"fmt"
	"testing"

	"go.laravel.com/model"

	documents "github.com/halogenhq/halogen-documents/go"
)

// AssertDocumentKept fails the test unless the plugin keeps record's document
// under key, "" for a document without keys, and its file is on its disk. It
// returns the newest version, of whichever tenant: a test is in none.
func AssertDocumentKept[M, U any](t testing.TB, ctx context.Context, document documents.Document[M, U], record *M, key string) *documents.KeptDocument {
	t.Helper()
	kept, err := model.Query[documents.KeptDocument]().
		WhereEq("document", document.ID()).
		WhereEq("record_type", model.MorphName[M]()).
		WhereEq("record_key", fmt.Sprint(model.Keys([]M{*record})[0])).
		WhereEq("document_key", key).
		OrderByDesc("id").
		Limit(1).
		Get(ctx)
	if err != nil {
		t.Fatalf("the kept documents can't be read: %v", err)
	}
	if len(kept) == 0 {
		t.Fatalf("the record has no kept %s", document.ID())
	}
	newest := &kept[0]
	contents, err := newest.Contents(ctx)
	if err != nil {
		t.Fatalf("the kept file can't be read: %v", err)
	}
	if len(contents) == 0 {
		t.Fatalf("the kept %s is an empty file", document.ID())
	}

	return newest
}

// AssertDocumentSent fails the test unless the newest version of record's
// document under key went to the address to. It returns the email's row.
func AssertDocumentSent[M, U any](t testing.TB, ctx context.Context, document documents.Document[M, U], record *M, key, to string) *documents.DocumentSend {
	t.Helper()
	newest := AssertDocumentKept(t, ctx, document, record, key)
	sent, err := model.Query[documents.DocumentSend]().
		WhereEq("document_id", newest.ID).
		WhereEq("recipient", to).
		OrderByDesc("id").
		Limit(1).
		Get(ctx)
	if err != nil {
		t.Fatalf("the sent documents can't be read: %v", err)
	}
	if len(sent) == 0 {
		t.Fatalf("the newest %s of the record didn't go to %s", document.ID(), to)
	}

	return &sent[0]
}
