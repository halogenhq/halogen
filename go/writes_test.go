package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http"
	"net/http/httptest"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// story is a fixture of forged and partial submissions: a post whose
// publication date shows only while it is published, and a note that the
// form leaves to its default.
type story struct {
	ID          int64   `json:"id"`
	Title       string  `json:"title"`
	Published   bool    `json:"published"`
	PublishedAt *string `json:"published_at"`
	Note        string  `json:"note"`
}

type storyUser struct {
	ID int64 `json:"id"`
}

func (storyUser) AuthIdentifier() string    { return "" }
func (storyUser) AuthPassword() string      { return "" }
func (storyUser) AuthRememberToken() string { return "" }

// expr returns the expression that text writes.
func expr(t *testing.T, text string) *schema.Expr {
	t.Helper()
	var expression schema.Expr
	if err := json.Unmarshal([]byte(text), &expression); err != nil {
		t.Fatal(err)
	}

	return &expression
}

// stories returns the resource of stories with inputs, which configure
// each field over the probe's resolved columns.
func stories(t *testing.T, configure func(inputs map[string]*bind.Input)) *Resource[story, storyUser] {
	t.Helper()
	probe, p := bind.NewProbe[story]()
	byColumn := map[string]*bind.Input{}
	var inputs []bind.Input
	for _, ptr := range []any{&p.Title, &p.Published, &p.PublishedAt, &p.Note} {
		field, err := probe.Resolve(ptr)
		if err != nil {
			t.Fatal(err)
		}
		inputs = append(inputs, bind.Input{Field: field, Label: field.Label()})
	}
	for i := range inputs {
		byColumn[inputs[i].Field.Column] = &inputs[i]
	}
	configure(byColumn)

	return &Resource[story, storyUser]{inputs: inputs, labels: NewLabels("Story")}
}

// submit returns a request that sends body as JSON.
func submit(method, body string) *web.Request {
	request := httptest.NewRequest(method, "/admin/stories", strings.NewReader(body))
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Accept", "application/json")

	return web.NewRequest(request)
}

// columns returns the columns that a write writes.
func columns(w written) []string {
	var written []string
	for _, input := range w.inputs {
		written = append(written, input.Field.Column)
	}

	return written
}

func TestASaveNeverWritesAFieldThatAnExpressionHides(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published_at"].Conditions.VisibleWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	})
	record := &story{ID: 5, Title: "TypeScript 6", Published: false}

	written, err := resource.validate(submit(http.MethodPatch, `{"title":"TypeScript 6 in practice","published":false,"published_at":"2026-01-01T09:00:00Z"}`), OperationEdit, record)
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title", "published"}) {
		t.Errorf("the save writes %v, not the title and the published flag alone", got)
	}
}

func TestASaveWritesOnlyTheFieldsThatItCarries(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	record := &story{ID: 5, Title: "TypeScript 6", Note: "Keep it short"}

	written, err := resource.validate(submit(http.MethodPatch, `{"title":"TypeScript 6 in practice"}`), OperationEdit, record)
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title"}) {
		t.Errorf("the save writes %v, not the title alone, so the note it leaves out would turn blank", got)
	}
}

func TestAFieldThatAForgedSaveCarriesIsntWrittenWhereTheOperationLocksIt(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published"].Unwritten = []schema.Operation{OperationEdit}
	})
	record := &story{ID: 2, Title: "Laravel for Rust"}

	written, err := resource.validate(submit(http.MethodPatch, `{"title":"Laravel for Rust at work","published":true}`), OperationEdit, record)
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title"}) {
		t.Errorf("the forged save writes %v, not the title alone", got)
	}
}

func TestACreateWritesTheDefaultOfAFieldThatItLeavesOut(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].Default = jsontext.Value(`"Keep it short"`)
		inputs["note"].RequiredOn = []schema.Operation{OperationCreate}
	})

	written, err := resource.validate(submit(http.MethodPost, `{"title":"Rust 1.92"}`), OperationCreate, nil)
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Contains(columns(written), "note") {
		t.Fatalf("the create writes %v, without the note's default", columns(written))
	}
	if got := written.scratch.Interface().(*story).Note; got != "Keep it short" {
		t.Errorf("the create writes the note %q, not its default", got)
	}
}

func TestAnExpressionRequiresAFieldOnTheServer(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published_at"].Conditions.RequiredWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	})

	_, err := resource.validate(submit(http.MethodPost, `{"title":"Rust 1.92","published":true}`), OperationCreate, nil)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields.Messages("published_at") == nil {
		t.Errorf("a published story without its date answers %v, not an error on published_at", err)
	}
}

func TestExpressionsThatNeverSettleFailOnTheirFields(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].Conditions.HiddenWhen = expr(t, `{"op":"filled","field":"title"}`)
	})

	_, err := resource.validate(submit(http.MethodPost, `{"title":"Rust 1.92"}`), OperationCreate, nil)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || !slices.Contains(invalid.Fields.Messages("title"), "The title field's expressions never settle.") {
		t.Errorf("a title hidden while it is filled answers %v, not that its expressions never settle", err)
	}
}

func TestASaveBindsAFieldAsItsValueAndWritesItsColumnFromIt(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].Wire = reflect.TypeFor[[]string]()
		inputs["note"].Dehydrate = func(wire, column reflect.Value) error {
			column.SetString(strings.Join(wire.Interface().([]string), ", "))
			return nil
		}
		inputs["published_at"].Wire = reflect.TypeFor[[]string]()
		inputs["published_at"].Link = &bind.Link{Relation: "editors"}
	})

	written, err := resource.validate(submit(http.MethodPost, `{"title":"Rust 1.92","note":["short","sharp"],"published_at":["3","5"]}`), OperationCreate, nil)
	if err != nil {
		t.Fatal(err)
	}
	if got := written.scratch.Interface().(*story).Note; got != "short, sharp" {
		t.Errorf("the note is written as %q", got)
	}
	if got := columns(written); slices.Contains(got, "published_at") {
		t.Errorf("the save writes %v, with the column of a relationship's links", got)
	}
	if len(written.links) != 1 || !slices.Equal(written.links[0].keys, []string{"3", "5"}) {
		t.Errorf("the save links %+v, not the records 3 and 5", written.links)
	}
}
