package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http"
	"reflect"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// sent reads body, a value of the contract's type, into T, as a handler
// binds the request that the renderer sends.
func sent[T any](t *testing.T, body any) T {
	t.Helper()
	encoded, err := json.Marshal(body)
	if err != nil {
		t.Fatal(err)
	}
	var read T
	if err := json.Unmarshal(encoded, &read); err != nil {
		t.Fatalf("%s doesn't read: %v", encoded, err)
	}

	return read
}

func TestABulkRunReadsTheContractsBody(t *testing.T) {
	run := sent[bulkRun](t, schema.BulkActionRun{
		BulkSelection: schema.BulkSelection{Keys: []string{"4", "7"}, Versions: schema.RecordVersions{"4": schema.IntVersion(2)}},
		Input:         map[string]jsontext.Value{"reason": jsontext.Value(`"spam"`)},
	})
	if !reflect.DeepEqual(run.Keys, []string{"4", "7"}) || run.All || run.Versions["4"] != 2.0 {
		t.Errorf("the run reads %+v", run)
	}
	all := sent[bulkRun](t, schema.BulkActionRun{BulkSelection: schema.BulkSelection{All: true, Except: []string{"3"}}, Input: map[string]jsontext.Value{}})
	if !all.All || !reflect.DeepEqual(all.Except, []string{"3"}) {
		t.Errorf("the run reads %+v", all)
	}
	if err := errors.Join(run.check(), all.check()); err != nil {
		t.Errorf("the contract's bodies are refused: %v", err)
	}
}

func TestABulkRunOnSomeRecordsAndEveryOneIsRefused(t *testing.T) {
	for _, body := range []string{
		`{"keys": ["4"], "all": true, "except": ["3"]}`,
		`{"keys": [], "all": true, "except": []}`,
		`{"keys": ["4"], "except": ["3"]}`,
		`{"all": true, "except": [], "versions": {"4": 2}}`,
	} {
		if err := sent[bulkRun](t, jsontext.Value(body)).check(); web.StatusOf(err) != http.StatusBadRequest {
			t.Errorf("%s answers %v, not a 400", body, err)
		}
	}
}

func TestAMessageReadsTheContractsBody(t *testing.T) {
	message := sent[messageInput](t, schema.DiscussionMessageWrite{
		Body:     "Ready, @Ada?",
		Mentions: []schema.RecordKey{schema.IntKey(3)},
		ParentID: schema.NewNullable("01JF6Z3Q8M5W7X9Y2A4B6C8D0E"),
	})
	if message.Body != "Ready, @Ada?" || message.ParentID != "01JF6Z3Q8M5W7X9Y2A4B6C8D0E" || len(message.Mentions) != 1 {
		t.Errorf("the message reads %+v", message)
	}
}

func TestAnUploadReadsTheContractsRequest(t *testing.T) {
	upload := sent[uploadRequest](t, schema.UploadRequest{
		UploadTarget: schema.UploadTarget{Resource: "posts", Record: "12", Action: "publish.schedule-post"},
		Field:        "cover",
	})
	if _, ok := upload.Page.Get(); ok || upload.Resource != "posts" || upload.Record != "12" || upload.Action != "publish.schedule-post" || upload.Field != "cover" {
		t.Errorf("the upload reads %+v", upload)
	}
	home := sent[uploadRequest](t, schema.UploadRequest{UploadTarget: schema.UploadTarget{Page: new("")}, Field: "logo"})
	if page, ok := home.Page.Get(); !ok || page == nil || *page != "" {
		t.Errorf("the home dashboard's upload reads %+v", home)
	}
}

func TestAViewsSaveAndChangeReadTheContractsBody(t *testing.T) {
	write := schema.SavedViewWrite{
		Name:      new("Ready"),
		Query:     schema.NewNullable("filter[status]=ready"),
		Layout:    schema.Null[schema.TableLayout](),
		Shared:    new(true),
		IsDefault: new(false),
	}
	stored := sent[storedView](t, write)
	if stored.Name != "Ready" || stored.Query != "filter[status]=ready" || stored.Layout != nil || !stored.Shared || stored.IsDefault {
		t.Errorf("the save reads %+v", stored)
	}
	changed := sent[changedView](t, write)
	if name, ok := changed.Name.Get(); !ok || name != "Ready" {
		t.Errorf("the change reads %+v", changed)
	}
	cleared := sent[changedView](t, schema.SavedViewWrite{Query: schema.Null[string]()})
	if query, ok := cleared.Query.Get(); !ok || query != nil || cleared.Name.Present {
		t.Errorf("the change reads %+v", cleared)
	}
}
