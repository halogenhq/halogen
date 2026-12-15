package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// fillNote is a live title's hook that reads what it was given and sets and
// changes every field.
func fillNote(read *map[string]jsontext.Value) func(context.Context, schema.Operation, map[string]jsontext.Value) (schema.FormStatePatch, error) {
	return func(_ context.Context, _ schema.Operation, values map[string]jsontext.Value) (schema.FormStatePatch, error) {
		*read = values
		return schema.FormStatePatch{
			State: map[string]jsontext.Value{"note": jsontext.Value(`"Filled"`), "published": jsontext.Value(`true`)},
			Fields: map[string]schema.FieldPatch{
				"note":         {Required: new(true)},
				"published_at": {Hidden: new(true)},
			},
		}, nil
	}
}

func TestALiveFieldsHookReadsAndChangesOnlyWhatTheUserMaySeeAndChange(t *testing.T) {
	var read map[string]jsontext.Value
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].StateUpdated = fillNote(&read)
		inputs["published"].EditableFor = deny
		inputs["published_at"].VisibleFor = deny
	})
	state := map[string]jsontext.Value{"title": jsontext.Value(`"Rust"`), "published_at": jsontext.Value(`"2026-01-01"`), "unknown": jsontext.Value(`1`)}

	patch, err := resource.updateState(t.Context(), schema.OperationCreate, "title", state)
	if err != nil {
		t.Fatal(err)
	}
	if _, ok := read["published_at"]; ok || len(read) != 1 {
		t.Errorf("the hook reads %v, not the title alone", read)
	}
	got, err := json.Marshal(patch)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"fields":{"note":{"required":true}},"state":{"note":"Filled"}}`; string(got) != want {
		t.Errorf("the patch is %s, not %s", got, want)
	}
}

func TestALiveFieldThatThePageDoesntShowOrThatTheUserMayNotChangeIsRefused(t *testing.T) {
	var read map[string]jsontext.Value
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].StateUpdated = fillNote(&read)
		inputs["title"].HiddenOn = []schema.Operation{schema.OperationEdit}
		inputs["note"].StateUpdated = fillNote(&read)
		inputs["note"].EditableFor = deny
	})
	for _, refused := range []struct {
		field     string
		operation schema.Operation
		status    int
	}{
		{"title", schema.OperationEdit, http.StatusNotFound},
		{"published", schema.OperationCreate, http.StatusNotFound},
		{"missing", schema.OperationCreate, http.StatusNotFound},
		{"note", schema.OperationCreate, http.StatusForbidden},
	} {
		_, err := resource.updateState(t.Context(), refused.operation, refused.field, nil)
		if status, ok := errors.AsType[*web.Error](err); !ok || status.Status != refused.status {
			t.Errorf("the %s field on %s answers %v, not %d", refused.field, refused.operation, err, refused.status)
		}
	}
}

func TestALiveFieldOfABlockRunsOverItsItemByItsPath(t *testing.T) {
	var read map[string]jsontext.Value
	title := bind.Input{Field: bind.Field{Column: "title"}, StateUpdated: func(_ context.Context, _ schema.Operation, values map[string]jsontext.Value) (schema.FormStatePatch, error) {
		read = values
		return schema.FormStatePatch{
			State:  map[string]jsontext.Value{"summary": jsontext.Value(`"Filled"`)},
			Fields: map[string]schema.FieldPatch{"summary": {Required: new(true)}},
		}, nil
	}}
	summary := bind.Input{Field: bind.Field{Column: "summary"}}
	sections := bind.Input{Field: bind.Field{Column: "sections"}, Items: &bind.Items{Blocks: true, Kinds: []bind.ItemKind{
		{Block: "heading", Inputs: []bind.Input{{Field: bind.Field{Column: "content"}}}},
		{Block: "story", Inputs: []bind.Input{title, summary}},
	}}}
	state := map[string]jsontext.Value{"sections": jsontext.Value(`[{"type":"heading","data":{"content":"News"}},{"type":"story","data":{"title":"Rust 2026","summary":""}}]`)}

	patch, err := updateState(t.Context(), []bind.Input{sections}, schema.OperationCreate, "sections.1.data.title", state)
	if err != nil {
		t.Fatal(err)
	}
	if string(read["title"]) != `"Rust 2026"` {
		t.Errorf("the hook read %v, not its story's values", read)
	}
	got, err := json.Marshal(patch, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"fields":{"sections.1.data.summary":{"required":true}},"state":{"sections.1.data.summary":"Filled"}}`; string(got) != want {
		t.Errorf("the patch is %s, not %s", got, want)
	}
	for _, field := range []string{"sections.0.data.title", "sections.7.data.title", "sections.1.title", "chapters.1.data.title"} {
		_, err := updateState(t.Context(), []bind.Input{sections}, schema.OperationCreate, field, state)
		if status, ok := errors.AsType[*web.Error](err); !ok || status.Status != http.StatusNotFound {
			t.Errorf("%s answers %v, not a 404", field, err)
		}
	}
}
