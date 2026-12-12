package halogen

import (
	"context"
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAModalsContentSendsTheEntriesThatTheUserSeesOnTheRecord(t *testing.T) {
	type review struct {
		ID     int64  `json:"id"`
		Body   string `json:"body"`
		Rating int    `json:"rating"`
		Notes  string `json:"notes"`
	}
	column := func(name string) func(context.Context, any, schema.ResourceRecord) (any, error) {
		return func(_ context.Context, _ any, attributes schema.ResourceRecord) (any, error) {
			return attributes[name], nil
		}
	}
	content := &bind.Infolist{Entries: []bind.Entry{
		{Name: "body", State: column("body"), URL: func(record any) string { return "/reviews/" + record.(*review).Body }},
		{Name: "rating", State: column("rating"), VisibleOn: func(record any) bool { return record.(*review).Rating > 0 }},
		{Name: "notes", State: column("notes"), VisibleFor: func(context.Context) (bool, error) { return false, nil }},
	}}

	states, err := modalContent(context.Background(), content, &review{ID: 1, Body: "great", Notes: "internal"})
	if err != nil {
		t.Fatal(err)
	}

	encoded, _ := json.Marshal(states, json.Deterministic(true))
	if want := `{"urls":{"body":"/reviews/great"},"values":{"body":"great"}}`; string(encoded) != want {
		t.Errorf("the content is %s, want %s", encoded, want)
	}
}
