package halogen

import (
	"context"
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
		inputs = append(inputs, bind.Input{Field: field, Label: field.Label(), Attribute: strings.ToLower(field.Label())})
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

// validating returns a precognitive request that sends body as JSON and
// validates the fields that only names.
func validating(body string, only ...string) *web.Request {
	request := submit(http.MethodPost, body)

	return request.WithContext(context.WithValue(request.Context(), precognitionKey{}, precognition{only: only, named: true}))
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

// deny is a field's ability that the user hasn't.
func deny(context.Context) (bool, error) {
	return false, nil
}

func TestASaveNeverWritesAFieldThatTheUserMayNotSeeOrChange(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published"].EditableFor = deny
		inputs["published_at"].Conditions.VisibleWhen = expr(t, `{"op":"isTrue","field":"published"}`)
		inputs["note"].VisibleFor = deny
	})
	record := &story{ID: 2, Title: "Laravel for Rust"}

	written, err := resource.validate(submit(http.MethodPatch, `{"title":"Laravel for Rust at work","published":true,"published_at":"2026-01-01T09:00:00Z","note":"Paid"}`), OperationEdit, record)
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title"}) {
		t.Errorf("the forged save writes %v, not the title alone", got)
	}
}

func TestAPrecognitiveRequestValidatesTheFieldsThatItNamesAndWritesNothing(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].RequiredOn = []schema.Operation{OperationCreate}
		inputs["note"].RequiredOn = []schema.Operation{OperationCreate}
	})

	_, err := resource.validate(validating(`{"title":"","note":""}`, "note"), OperationCreate, nil)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields.Messages("note") == nil || invalid.Fields.Messages("title") != nil {
		t.Errorf("a step that names the note answers %v, not the note's error alone", err)
	}
	if _, err := resource.validate(validating(`{"title":"","note":"Keep it short"}`, "note"), OperationCreate, nil); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a valid step answers %v, not that it is valid", err)
	}
	if !(precognition{}).validates("title") || (precognition{named: true}).validates("title") {
		t.Error("a request without the header doesn't validate every field, or one that names none validates some")
	}
}

func TestAPrecognitiveRequestLeavesAValueOfTheWrongTypeToTheFieldThatHoldsIt(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	body := `{"title":"Rust 1.92","published":"maybe"}`

	if _, err := resource.validate(validating(body, "title"), OperationCreate, nil); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a valid title beside an unnamed flag of the wrong type answers %v, not that it is valid", err)
	}
	_, err := resource.validate(validating(body, "published"), OperationCreate, nil)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields.Messages("published") == nil || invalid.Fields.Messages("title") != nil {
		t.Errorf("a step that names the flag answers %v, not the flag's error alone", err)
	}
}

func TestAValidationMessageReplacesItsRulesMessageAndNamesTheAttribute(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].RequiredOn = []schema.Operation{OperationCreate}
		inputs["title"].Attribute = "headline"
		inputs["title"].Messages = map[string]string{"required": "Give the story a :attribute."}
	})

	_, err := resource.validate(submit(http.MethodPost, `{"title":""}`), OperationCreate, nil)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || !slices.Equal(invalid.Fields.Messages("title"), []string{"Give the story a headline."}) {
		t.Errorf("a blank title answers %v, not its own message", err)
	}
}

func TestADependentSelectChoosesAmongTheOptionsOfItsParentsValues(t *testing.T) {
	notes := map[string][]string{"Rust": {"Short", "Long"}, "Go": {"Short"}}
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].Parents = []string{"title"}
		inputs["note"].Options = func(_ context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			var options []schema.SelectOption
			for _, note := range notes[query.Parents[0]] {
				options = append(options, schema.SelectOption{Value: note, Label: note})
			}
			return options, nil
		}
	})
	record := &story{ID: 5, Title: "Rust", Note: "Long"}

	for body, valid := range map[string]bool{
		`{"note":"Short"}`:               true,
		`{"title":"Go","note":"Short"}`:  true,
		`{"title":"Rust"}`:               true,
		`{"title":"Go"}`:                 false,
		`{"note":"Medium"}`:              false,
		`{"title":"Go","note":"Long"}`:   false,
		`{"title":"Elixir","note":null}`: true,
	} {
		_, err := resource.validate(submit(http.MethodPatch, body), OperationEdit, record)
		invalid, ok := errors.AsType[*web.InputError](err)
		switch {
		case valid && err != nil:
			t.Errorf("%s answers %v", body, err)
		case !valid && (!ok || !slices.Equal(invalid.Fields.Messages("note"), []string{"The selected note is invalid."})):
			t.Errorf("%s answers %v, not that the note is invalid", body, err)
		}
	}
}

func TestADependentMultipleSelectChoosesEachValueAmongItsParentsOptions(t *testing.T) {
	topics := map[string][]string{"Rust": {"Traits", "Async"}, "Go": {"Goroutines"}}
	resource := stories(t, func(inputs map[string]*bind.Input) {
		note := inputs["note"]
		note.Wire = reflect.TypeFor[[]string]()
		note.Dehydrate = func(wire, column reflect.Value) error {
			column.SetString(strings.Join(wire.Interface().([]string), ","))
			return nil
		}
		note.Format = func(stored jsontext.Value) (jsontext.Value, error) {
			var text string
			if err := json.Unmarshal(stored, &text); err != nil {
				return nil, err
			}
			return json.Marshal(strings.FieldsFunc(text, func(r rune) bool { return r == ',' }))
		}
		note.Parents = []string{"title"}
		note.Options = func(_ context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			var options []schema.SelectOption
			for _, topic := range topics[query.Parents[0]] {
				options = append(options, schema.SelectOption{Value: topic, Label: topic})
			}
			return options, nil
		}
	})
	record := &story{ID: 5, Title: "Rust", Note: "Traits,Async"}

	for _, test := range []struct {
		operation schema.Operation
		body      string
		valid     bool
	}{
		{OperationCreate, `{"title":"Rust","note":["Traits","Async"]}`, true},
		{OperationCreate, `{"title":"Rust","note":["Traits","Goroutines"]}`, false},
		{OperationCreate, `{"title":"Go","note":[]}`, true},
		{OperationEdit, `{"note":["Traits"]}`, true},
		{OperationEdit, `{"note":["Async","Goroutines"]}`, false},
		{OperationEdit, `{"title":"Go"}`, false},
		{OperationEdit, `{"title":"Go","note":["Goroutines"]}`, true},
		{OperationEdit, `{"title":"Go","note":[]}`, true},
	} {
		var stored *story
		method := http.MethodPost
		if test.operation == OperationEdit {
			stored, method = record, http.MethodPatch
		}
		_, err := resource.validate(submit(method, test.body), test.operation, stored)
		invalid, ok := errors.AsType[*web.InputError](err)
		switch {
		case test.valid && err != nil:
			t.Errorf("%s answers %v", test.body, err)
		case !test.valid && (!ok || !slices.Equal(invalid.Fields.Messages("note"), []string{"The selected note is invalid."})):
			t.Errorf("%s answers %v, not that the note is invalid", test.body, err)
		}
	}
}

func TestACreateWritesTheDefaultThatItsFunctionGivesTheRequest(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].DefaultFunc = func(context.Context) (jsontext.Value, error) { return jsontext.Value(`"Written for you"`), nil }
	})

	written, err := resource.validate(submit(http.MethodPost, `{"title":"Rust 1.92"}`), OperationCreate, nil)
	if err != nil {
		t.Fatal(err)
	}
	if got := written.scratch.Interface().(*story).Note; got != "Written for you" {
		t.Errorf("the create writes the note %q, not its computed default", got)
	}
}

func TestAComputedDefaultSettlesTheExpressionsThatReadIt(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published"].DefaultFunc = func(context.Context) (jsontext.Value, error) { return jsontext.Value(`true`), nil }
		inputs["published_at"].Conditions.VisibleWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	})

	written, err := resource.validate(submit(http.MethodPost, `{"title":"Rust 1.92","published_at":"2026-01-01T09:00:00Z"}`), OperationCreate, nil)
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Contains(got, "published_at") {
		t.Errorf("the create writes %v, without the date that the computed published flag shows", got)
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

func TestAFormThatItsRecordDisablesWritesNothingAndShowsLocked(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	resource.disabledWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	resource.declared.Form.Components = []schema.Component{{Component: "TextInput", Props: map[string]jsontext.Value{"name": jsontext.Value(`"title"`)}}}
	body := `{"title":"TypeScript 6 in practice","published":false}`

	written, err := resource.validate(submit(http.MethodPatch, body), OperationEdit, &story{ID: 5, Published: true})
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); len(got) > 0 {
		t.Errorf("a save of a published story writes %v", got)
	}
	written, err = resource.validate(submit(http.MethodPatch, body), OperationEdit, &story{ID: 5})
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title", "published"}) {
		t.Errorf("a save of a draft writes %v", got)
	}

	locked, err := resource.lockedForm(t.Context(), &story{ID: 5, Published: true})
	if err != nil {
		t.Fatal(err)
	}
	if locked == nil || locked.Locked == nil || !*locked.Locked || string(locked.Components[0].Props["readOnly"]) != "true" {
		t.Errorf("a published story's form is %+v", locked)
	}
	if draft, err := resource.lockedForm(t.Context(), &story{ID: 5}); err != nil || draft != nil {
		t.Errorf("a draft's form is locked: %+v (%v)", draft, err)
	}
}

func TestACurrentPasswordIsCheckedOnlyOnceTheInputIsValidAndNeverOnAPrecognitiveRequest(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].CurrentPassword = true
	})
	if _, err := resource.validate(validating(`{"note":"secret"}`, "note"), OperationEdit, &story{ID: 5}); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a precognitive request answers %v", err)
	}
}

func TestEachTextOfAListIsCleanedForTheRequest(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].Clean = func(ctx context.Context, value any) any {
			if text, ok := value.(string); ok && !bind.FormDefaultsOf(ctx).WithoutTrim {
				return strings.TrimSpace(text)
			}
			return value
		}
	})
	request := submit(http.MethodPost, `{"title":" Rust ","note":" kept "}`)
	resource.clean(request, OperationCreate)
	input, err := request.Bind[map[string]any]()
	if err != nil {
		t.Fatal(err)
	}
	if input["title"] != "Rust" || input["note"] != " kept " {
		t.Errorf("the request holds %v", input)
	}
	request = submit(http.MethodPost, `{"title":" Rust "}`)
	request = request.WithContext(bind.WithFormDefaults(request.Context(), bind.FormDefaults{WithoutTrim: true}))
	resource.clean(request, OperationCreate)
	if input, err = request.Bind[map[string]any](); err != nil || input["title"] != " Rust " {
		t.Errorf("a panel without trim's request holds %v (%v)", input, err)
	}
}
