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
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Forged and partial submissions: its date shows only while it is published, and the form leaves its note to a default.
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

func expr(t *testing.T, text string) *schema.Expr {
	t.Helper()
	var expression schema.Expr
	if err := json.Unmarshal([]byte(text), &expression); err != nil {
		t.Fatal(err)
	}

	return &expression
}

// configure sets each field over the probe's resolved columns.
func stories(t *testing.T, configure func(inputs map[string]*bind.Input)) *resource {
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

	return &resource{model: rows.ModelOf[story](), records: tableRecords{}, users: users.Of[storyUser](), resolved: resolution{inputs: inputs}, labels: labelsOf("Story")}
}

func submit(method, body string) *web.Request {
	request := httptest.NewRequest(method, "/admin/stories", strings.NewReader(body))
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Accept", "application/json")

	return web.NewRequest(request)
}

// The context of a request that carries nothing of the panel.
func requestContext() context.Context {
	return submit(http.MethodPost, "").Context()
}

// The write of a page's form whose body is body.
func formWrite(body string) write {
	w := write{values: map[string]jsontext.Value{}}
	if err := json.Unmarshal([]byte(body), &w.values); err != nil {
		panic(err)
	}

	return w
}

// A Precognition request's, which validates the fields that only names.
func asking(body string, only ...string) write {
	w := formWrite(body)
	w.check = &validate.Precognition{Only: only, Named: true}

	return w
}

func columns(w written) []string {
	var written []string
	for _, input := range w.inputs {
		written = append(written, input.Field.Column)
	}

	return written
}

func TestASaveWritesOnlyTheFieldsThatItCarries(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	record := &story{ID: 5, Title: "TypeScript 6", Note: "Keep it short"}

	written, err := resource.validate(requestContext(), schema.OperationEdit, record, formWrite(`{"title":"TypeScript 6 in practice"}`))
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title"}) {
		t.Errorf("the save writes %v, not the title alone, so the note it leaves out would turn blank", got)
	}
}

func TestASaveLeavesABlankPasswordOut(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].Password = true
	})
	for body, want := range map[string][]string{
		`{"title":"TypeScript 6","note":""}`:         {"title"},
		`{"title":"TypeScript 6","note":"  "}`:       {"title"},
		`{"title":"TypeScript 6","note":"hunter22"}`: {"title", "note"},
	} {
		written, err := resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5, Note: "hash"}, formWrite(body))
		if err != nil {
			t.Fatal(err)
		}
		if got := columns(written); !slices.Equal(got, want) {
			t.Errorf("a save of %s writes %v, not %v", body, got, want)
		}
	}
}

func TestACreateWritesTheDefaultOfAFieldThatItLeavesOut(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].Default = jsontext.Value(`"Keep it short"`)
		inputs["note"].RequiredOn = []schema.Operation{schema.OperationCreate}
	})

	written, err := resource.validate(requestContext(), schema.OperationCreate, nil, formWrite(`{"title":"Rust 1.92"}`))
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

	_, err := resource.validate(requestContext(), schema.OperationCreate, nil, formWrite(`{"title":"Rust 1.92","published":true}`))
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields.Messages("published_at") == nil {
		t.Errorf("a published story without its date answers %v, not an error on published_at", err)
	}
}

func TestExpressionsThatNeverSettleFailOnTheirFields(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].Conditions.HiddenWhen = expr(t, `{"op":"filled","field":"title"}`)
	})

	_, err := resource.validate(requestContext(), schema.OperationCreate, nil, formWrite(`{"title":"Rust 1.92"}`))
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || !slices.Contains(invalid.Fields.Messages("title"), "The title field can't be worked out. Tell an admin.") {
		t.Errorf("a title hidden while it is filled answers %v, not that its expressions never settle", err)
	}
}

var deny = &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}

func TestAPrecognitiveRequestLeavesAValueOfTheWrongTypeToTheFieldThatHoldsIt(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	body := `{"title":"Rust 1.92","published":"maybe"}`

	if _, err := resource.validate(requestContext(), schema.OperationCreate, nil, asking(body, "title")); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a valid title beside an unnamed flag of the wrong type answers %v, not that it is valid", err)
	}
	_, err := resource.validate(requestContext(), schema.OperationCreate, nil, asking(body, "published"))
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields.Messages("published") == nil || invalid.Fields.Messages("title") != nil {
		t.Errorf("a step that names the flag answers %v, not the flag's error alone", err)
	}
}

func TestAValidationMessageReplacesItsRulesMessageAndNamesTheAttribute(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].RequiredOn = []schema.Operation{schema.OperationCreate}
		inputs["title"].Attribute = "headline"
		inputs["title"].Messages = map[string]i18n.Label{"required": i18n.LabelOf("Give the story a :attribute.")}
	})

	_, err := resource.validate(requestContext(), schema.OperationCreate, nil, formWrite(`{"title":""}`))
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
		_, err := resource.validate(requestContext(), schema.OperationEdit, record, formWrite(body))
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
		{schema.OperationCreate, `{"title":"Rust","note":["Traits","Async"]}`, true},
		{schema.OperationCreate, `{"title":"Rust","note":["Traits","Goroutines"]}`, false},
		{schema.OperationCreate, `{"title":"Go","note":[]}`, true},
		{schema.OperationEdit, `{"note":["Traits"]}`, true},
		{schema.OperationEdit, `{"note":["Async","Goroutines"]}`, false},
		{schema.OperationEdit, `{"title":"Go"}`, false},
		{schema.OperationEdit, `{"title":"Go","note":["Goroutines"]}`, true},
		{schema.OperationEdit, `{"title":"Go","note":[]}`, true},
	} {
		var stored *story
		if test.operation == schema.OperationEdit {
			stored = record
		}
		_, err := resource.validate(requestContext(), test.operation, stored, formWrite(test.body))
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

	written, err := resource.validate(requestContext(), schema.OperationCreate, nil, formWrite(`{"title":"Rust 1.92"}`))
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

	written, err := resource.validate(requestContext(), schema.OperationCreate, nil, formWrite(`{"title":"Rust 1.92","published_at":"2026-01-01T09:00:00Z"}`))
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

	written, err := resource.validate(requestContext(), schema.OperationCreate, nil, formWrite(`{"title":"Rust 1.92","note":["short","sharp"],"published_at":["3","5"]}`))
	if err != nil {
		t.Fatal(err)
	}
	if got := written.scratch.Interface().(*story).Note; got != "short, sharp" {
		t.Errorf("the note is written as %q", got)
	}
	if got := columns(written); slices.Contains(got, "published_at") {
		t.Errorf("the save writes %v, with the column of a relationship's links", got)
	}
	if len(written.related) != 1 || !slices.Equal(written.related[0].value.([]string), []string{"3", "5"}) {
		t.Errorf("the save links %+v, not the records 3 and 5", written.related)
	}
}

func TestAHookWritesWhatItSetsOfTheFormsFieldsAlone(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	written, err := resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5}, formWrite(`{"title":"TypeScript 6"}`))
	if err != nil {
		t.Fatal(err)
	}

	values := resource.formValues(&written, schema.OperationEdit)
	data := formDataOf(written.scratch.Interface().(*story), values)
	record := data.Record()
	if title, ok := data.Get(&record.Title); !ok || title != "TypeScript 6" {
		t.Errorf("the hook reads the title as %q (%v), not the request's", title, ok)
	}
	if _, ok := data.Get(&record.Note); ok {
		t.Error("the hook reads the note, which the save leaves out, as written")
	}
	data.Set(&record.Note, "Keep it short")
	data.Set(&record.ID, 9)
	if got := columns(written); !slices.Equal(got, []string{"title"}) {
		t.Errorf("the hook changes the write's own fields to %v", got)
	}
	written.inputs = values.Written
	if got := columns(written); !slices.Equal(got, []string{"title", "note"}) {
		t.Errorf("the save writes %v, not the title and the note that the hook set", got)
	}
	if values.Err != nil {
		t.Fatal(values.Err)
	}

	outside := ""
	data.Set(&outside, "Keep it short")
	if values.Err == nil {
		t.Error("a hook that sets a string outside the record fails nothing")
	}
}

func TestTheRulesOfAColumnRunOnItsFieldWithTheRecord(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	var checked *story
	resource.resolved.columnRules = map[string][]rulesFunc{
		"title": {readOver(func(_ context.Context, record *story) ([]validation.Rule, error) {
			checked = record
			return []validation.Rule{rule.In(record.Title)}, nil
		})},
	}
	record := &story{ID: 5, Title: "TypeScript 6"}

	_, err := resource.validate(requestContext(), schema.OperationEdit, record, formWrite(`{"title":"TypeScript 7"}`))
	if invalid, ok := errors.AsType[*web.InputError](err); !ok || len(invalid.Fields.Messages("title")) == 0 {
		t.Errorf("a title that the column's rules refuse saves with %v", err)
	}
	if checked != record {
		t.Errorf("the rules check %v, not the record being saved", checked)
	}
}

func TestASaveOfALockedFormFailsBeforeItValidates(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].RequiredOn = []schema.Operation{schema.OperationEdit}
	})
	resource.formLocked = readOver(func(_ context.Context, record *story) (string, error) {
		if record.Published {
			return "This story is out, so it can't change.", nil
		}
		return "", nil
	})

	err := resource.update(requestContext(), &story{ID: 5, Title: "TypeScript 6", Published: true}, formWrite(`{"title":""}`))
	failed, ok := errors.AsType[*web.Error](err)
	if !ok || failed.Status != http.StatusConflict || failed.Message != "This story is out, so it can't change." {
		t.Errorf("the save of a locked form fails with %v, not a 409 with its reason", err)
	}
}

func TestASaveButtonSetsItsFieldsUnderTheirOwnRules(t *testing.T) {
	publish := &bind.SaveButton{Schema: schema.SaveButton{Name: "publish", Values: map[string]jsontext.Value{"published": jsontext.Value(`true`)}}}
	pressed := func(body string) write {
		sent := formWrite(body)
		sent.button = publish
		return sent
	}
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published_at"].Conditions.RequiredWhen = expr(t, `{"op":"isTrue","field":"published"}`)
		inputs["title"].Conditions.DisabledWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	})
	_, err := resource.validate(requestContext(), schema.OperationCreate, nil, pressed(`{"title":"Rust 1.92","published":false}`))
	if invalid, ok := errors.AsType[*web.InputError](err); !ok || invalid.Fields.Messages("published_at") == nil {
		t.Errorf("a story published without its date answers %v, not an error on published_at", err)
	}
	written, err := resource.validate(requestContext(), schema.OperationCreate, nil, pressed(`{"title":"Rust 1.92","published":false,"published_at":"2026-05-01"}`))
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Contains(got, "title") || !written.scratch.Interface().(*story).Published {
		t.Errorf("the button writes %v, not its value with the title that the user typed", got)
	}
	// A field that the form closes as it stands stays closed.
	written, err = resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5, Published: true}, pressed(`{"title":"Forged","published":true,"published_at":"2026-05-01"}`))
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); slices.Contains(got, "title") {
		t.Errorf("the button writes %v, with a title that the form keeps closed", got)
	}
}

func TestASaveButtonThatThePageDoesntOfferIsRefused(t *testing.T) {
	for name, configure := range map[string]func(inputs map[string]*bind.Input, button *bind.SaveButton){
		"a button for others": func(_ map[string]*bind.Input, button *bind.SaveButton) { button.VisibleFor = deny },
		"a button of the other page": func(_ map[string]*bind.Input, button *bind.SaveButton) {
			button.Schema.HiddenOn = []schema.Operation{schema.OperationEdit}
		},
		"a button whose condition fails": func(_ map[string]*bind.Input, button *bind.SaveButton) {
			button.Schema.VisibleWhen = expr(t, `{"op":"filled","field":"note"}`)
		},
		"a field that the user can't write": func(inputs map[string]*bind.Input, _ *bind.SaveButton) { inputs["published"].EditableFor = deny },
		"a field that the user can't see":   func(inputs map[string]*bind.Input, _ *bind.SaveButton) { inputs["published"].VisibleFor = deny },
		"a field that its value closes": func(inputs map[string]*bind.Input, _ *bind.SaveButton) {
			inputs["published"].Conditions.DisabledWhen = expr(t, `{"op":"isTrue","field":"published"}`)
		},
	} {
		sent := formWrite(`{"title":"Rust 1.92","published":false}`)
		sent.button = &bind.SaveButton{Schema: schema.SaveButton{Name: "publish", Values: map[string]jsontext.Value{"published": jsontext.Value(`true`)}}}
		resource := stories(t, func(inputs map[string]*bind.Input) { configure(inputs, sent.button) })
		_, err := resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5}, sent)
		if _, isInput := errors.AsType[*web.InputError](err); err == nil || isInput {
			t.Errorf("%s answers %v, not a refusal", name, err)
		}
	}
}

func TestAFormThatItsRecordDisablesWritesNothingAndShowsLocked(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	resource.resolved.disabledWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	resource.resolved.declared.Form.Components = []schema.Component{{Component: "TextInput", Props: map[string]jsontext.Value{"name": jsontext.Value(`"title"`)}}}
	body := `{"title":"TypeScript 6 in practice","published":false}`

	written, err := resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5, Published: true}, formWrite(body))
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); len(got) > 0 {
		t.Errorf("a save of a published story writes %v", got)
	}
	written, err = resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5}, formWrite(body))
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title", "published"}) {
		t.Errorf("a save of a draft writes %v", got)
	}

	ctx := laraveltest.New(t, laravel.Options{}).Context()
	locked, err := resource.lockedForm(ctx, &story{ID: 5, Published: true})
	if err != nil {
		t.Fatal(err)
	}
	if locked == nil || locked.Locked == nil || !*locked.Locked || string(locked.Components[0].Props["readOnly"]) != "true" {
		t.Errorf("a published story's form is %+v", locked)
	}
	if draft, err := resource.lockedForm(ctx, &story{ID: 5}); err != nil || draft != nil {
		t.Errorf("a draft's form is locked: %+v (%v)", draft, err)
	}
}

func TestAFormLockedForAReasonShowsTheReasonAboveItsReadOnlyFields(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	resource.formLocked = readOver(func(_ context.Context, record *story) (string, error) {
		if record.Published {
			return "This story is out, so it can't change.", nil
		}
		return "", nil
	})
	resource.resolved.declared.Form.Components = []schema.Component{{Component: "TextInput", Props: map[string]jsontext.Value{"name": jsontext.Value(`"title"`)}}}

	ctx := laraveltest.New(t, laravel.Options{}).Context()
	locked, err := resource.lockedForm(ctx, &story{ID: 5, Published: true})
	if err != nil {
		t.Fatal(err)
	}
	if locked == nil || locked.Locked == nil || !*locked.Locked || len(locked.Components) != 2 {
		t.Fatalf("a published story's form is %+v", locked)
	}
	notice, title := locked.Components[0], locked.Components[1]
	if notice.Component != "Callout" || string(notice.Props["heading"]) != `"This story is out, so it can't change."` || string(notice.Props["status"]) != `"warning"` {
		t.Errorf("the form opens with %+v, not a warning with the reason", notice)
	}
	if string(title.Props["readOnly"]) != "true" {
		t.Errorf("the title of a locked form is %+v", title)
	}
	if draft, err := resource.lockedForm(ctx, &story{ID: 5}); err != nil || draft != nil {
		t.Errorf("a draft's form is locked: %+v (%v)", draft, err)
	}
}

func TestACurrentPasswordIsCheckedOnlyOnceTheInputIsValidAndNeverOnAPrecognitiveRequest(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].CurrentPassword = true
	})
	if _, err := resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5}, asking(`{"note":"secret"}`, "note")); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a precognitive request answers %v", err)
	}
}

func TestAFieldCleansItsValueAsTheRequestsPanelSays(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].Clean = func(ctx context.Context, value any) any {
			if text, ok := value.(string); ok && !bind.FormDefaultsOf(ctx).WithoutTrim {
				return strings.TrimSpace(text)
			}
			return value
		}
	})
	for title, defaults := range map[string]bind.FormDefaults{"Rust": {}, " Rust ": {WithoutTrim: true}} {
		written, err := resource.validate(bind.WithFormDefaults(requestContext(), defaults), schema.OperationCreate, nil, formWrite(`{"title":" Rust ","note":" kept "}`))
		if err != nil {
			t.Fatal(err)
		}
		if got := written.scratch.Interface().(*story); got.Title != title || got.Note != " kept " {
			t.Errorf("under %+v the create writes %+v", defaults, got)
		}
	}
}

func TestAnEditsExpressionReadsTheRecordsValueOfAFieldThatTheSaveLeavesOut(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published_at"].Conditions.RequiredWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	})

	_, err := resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5, Published: true}, formWrite(`{"title":"Rust 1.92","published_at":null}`))
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields.Messages("published_at") == nil {
		t.Errorf("a save that clears a published story's date answers %v, not an error on published_at", err)
	}
}

func TestASectionsSaveValidatesAndWritesTheFieldsItSendsAlone(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].RequiredOn = []schema.Operation{schema.OperationEdit}
	})
	record := &story{ID: 5, Title: "TypeScript 6"}
	if _, err := resource.validate(requestContext(), schema.OperationEdit, record, formWrite(`{"title":"TypeScript 6 in practice"}`)); web.StatusOf(err) != http.StatusUnprocessableEntity {
		t.Fatalf("a whole save without its note answers %v, not a 422", err)
	}
	section := formWrite(`{"title":"TypeScript 6 in practice"}`)
	section.kind = writeSection
	written, err := resource.validate(requestContext(), schema.OperationEdit, record, section)
	if err != nil {
		t.Fatal(err)
	}
	if got := columns(written); !slices.Equal(got, []string{"title"}) {
		t.Errorf("the section's save writes %v, not its title alone", got)
	}
}

// A write is a value: what one writes, checks or compares travels with it, never on the request that brought it.
func TestWritesOfOneRequestSeeNothingOfEachOther(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].RequiredOn = []schema.Operation{schema.OperationEdit}
	})
	record := &story{ID: 5, Title: "TypeScript 6"}
	// A request that asks about the title alone, as its Precognition headers would.
	ctx := validate.WithPrecognition(requestContext(), validate.Precognition{Only: []string{"title"}, Named: true})

	if _, err := resource.validate(ctx, schema.OperationEdit, record, asking(`{"title":"TypeScript 6 in practice"}`, "title")); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a check of the title answers %v, not that it is valid", err)
	}
	section := formWrite(`{"title":"TypeScript 6 in practice"}`)
	section.kind = writeSection
	written, err := resource.validate(ctx, schema.OperationEdit, record, section)
	if err != nil || !slices.Equal(columns(written), []string{"title"}) {
		t.Errorf("the section writes %v, failing on %v", columns(written), err)
	}
	_, err = resource.validate(ctx, schema.OperationEdit, record, formWrite(`{"title":"TypeScript 6 in practice"}`))
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields.Messages("note") == nil {
		t.Errorf("the whole form's save after them answers %v, not the note that it requires", err)
	}
	cell := formWrite(`{"published":true}`)
	cell.kind = writeCell
	written, err = resource.validate(ctx, schema.OperationEdit, record, cell)
	if err != nil || !slices.Equal(columns(written), []string{"published"}) {
		t.Errorf("a cell writes %v, failing on %v", columns(written), err)
	}
}

func TestACellRefusesAFieldThatTheFormLeavesOutOfTheRecord(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published_at"].Conditions.VisibleWhen = expr(t, `{"op":"isTrue","field":"published"}`)
		inputs["note"].Conditions.DisabledWhen = expr(t, `{"op":"isTrue","field":"published"}`)
	})
	for _, test := range []struct {
		body      string
		published bool
		written   []string
	}{
		{`{"title":"Go 1.27"}`, true, []string{"title"}},
		{`{"note":"Keep it short"}`, false, []string{"note"}},
		{`{"note":"Keep it short"}`, true, nil},
		{`{"published_at":"2026-12-01T09:00:00Z"}`, true, []string{"published_at"}},
		{`{"published_at":"2026-12-01T09:00:00Z"}`, false, nil},
		// A move writes two fields or none.
		{`{"title":"Go 1.27","published_at":"2026-12-01T09:00:00Z"}`, false, nil},
	} {
		cell := formWrite(test.body)
		cell.kind = writeCell
		written, err := resource.validate(requestContext(), schema.OperationEdit, &story{ID: 5, Title: "Go", Published: test.published}, cell)
		if refused := web.StatusOf(err) == http.StatusForbidden; refused != (test.written == nil) || !refused && err != nil {
			t.Errorf("a cell that sends %s to a story published (%v) answers %v", test.body, test.published, err)
		}
		if got := columns(written); !slices.Equal(got, test.written) {
			t.Errorf("a cell that sends %s to a story published (%v) writes %v, not %v", test.body, test.published, got, test.written)
		}
	}
}

func TestASavedRecordGoesToThePageItsPanelNamesThatTheUserMayOpen(t *testing.T) {
	for _, test := range []struct {
		page             RedirectPage
		canView, canEdit bool
		route            string
	}{
		{RedirectPageEdit, true, true, "edit"},
		{RedirectPageView, true, true, "show"},
		{RedirectPageIndex, true, true, "index"},
		{RedirectPageEdit, true, false, "show"},
		{RedirectPageView, false, true, "edit"},
		{RedirectPageEdit, false, false, "index"},
		{RedirectPageView, false, false, "index"},
	} {
		if got := savedRoute(test.page, test.canView, test.canEdit); got != test.route {
			t.Errorf("page %d for a user who may view (%v) and update (%v) goes to %s, not %s", test.page, test.canView, test.canEdit, got, test.route)
		}
	}
}

func TestACreatePagesURLFillsTheFieldsThatACreateWritesWithValuesOfTheirTypes(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["note"].Unwritten = []schema.Operation{schema.OperationCreate}
	})
	field := func(name string) schema.Component {
		return schema.Component{Component: "TextInput", Props: map[string]jsontext.Value{"name": jsontext.Value(`"` + name + `"`)}}
	}
	create := schema.Form{Components: []schema.Component{field("title"), field("published"), field("published_at"), field("note")}}

	values, err := resource.filledWith(laraveltest.New(t, laravel.Options{}).Context(), fillOf(map[string][]string{
		"fill[title]":        {"12"},
		"fill[published]":    {"maybe"},
		"fill[published_at]": {"2026-12-01T09:00:00Z"},
		"fill[note]":         {"Keep it short"},
		"fill[id]":           {"3"},
	}))
	if err != nil {
		t.Fatal(err)
	}
	defaults := map[string]string{}
	for _, component := range bind.Fill(create, values).Components {
		if value, ok := component.Props["default"]; ok {
			defaults[nameOf(component)] = string(value)
		}
	}
	want := map[string]string{"title": `"12"`, "published_at": `"2026-12-01T09:00:00Z"`}
	if !reflect.DeepEqual(defaults, want) {
		t.Errorf("the create page starts with %v, not %v", defaults, want)
	}

	query, err := resource.fillQuery(fillOver([]func(data *form.FormData[story]){func(data *form.FormData[story]) {
		data.Set(&data.Record().Title, "Go 1.27")
		data.Set(&data.Record().Published, true)
		data.Set(&data.Record().Note, "Not on a create")
	}}))
	if err != nil {
		t.Fatal(err)
	}
	if got := query.Encode(); got != "fill%5Bpublished%5D=true&fill%5Btitle%5D=Go+1.27" {
		t.Errorf("the create page's URL fills %s", got)
	}
}

// The user may move a night to another city, and not to another country, so the item leaves its country out.
func TestADependentSelectOfARelatedRecordReadsAParentThatItsItemLeavesOut(t *testing.T) {
	cities := func(_ context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
		return map[string][]schema.SelectOption{"vn": {{Value: "han"}, {Value: "hue"}}, "jp": {{Value: "kyo"}}}[query.Parents[0]], nil
	}
	night := []bind.Input{
		{Field: bind.Field{Column: "country"}, EditableFor: deny},
		{Field: bind.Field{Column: "city"}, Attribute: "city", Options: cities, Parents: []string{"country"}},
	}
	inputs := []bind.Input{{
		Field:    bind.Field{Column: "nights"},
		Items:    &bind.Items{Kinds: []bind.ItemKind{{Inputs: night}}},
		Children: &bind.Children{Key: bind.Field{Column: "id"}, Inputs: night},
	}}
	stored := schema.ResourceRecord{"nights": jsontext.Value(`[{"id":1,"country":"jp","city":"kyo"},{"id":2,"country":"vn","city":"han"}]`)}

	for city, valid := range map[string]bool{"han": true, "hue": true, "kyo": false} {
		input := map[string]any{"nights": []any{map[string]any{"id": 2.0, "country": "jp", "city": city}}}
		submitted, err := validate.Submitted(t.Context(), inputs, input, nil, bind.States{}, schema.OperationEdit)
		if err != nil {
			t.Fatal(err)
		}
		err = validate.Choices(t.Context(), inputs, submitted, stored)
		if invalid, ok := errors.AsType[*web.InputError](err); valid && err != nil || !valid && (!ok || invalid.Fields[0].Field != "nights.0.city") {
			t.Errorf("%s answered %v", city, err)
		}
	}
}

func TestAnUndoHoldsThoughARelatedRecordChangedSinceTheRun(t *testing.T) {
	// The note stands for a has-many repeater's items, which change without the record.
	ctx := laraveltest.New(t, laravel.Options{}).Context()
	resource := stories(t, func(inputs map[string]*bind.Input) { inputs["note"].Children = &bind.Children{} })
	for _, undo := range []struct {
		previous string
		holds    bool
	}{{`{"title":"Rust"}`, true}, {`{"title":"Rust","note":"one slot"}`, false}} {
		var previous schema.ResourceRecord
		if err := json.Unmarshal([]byte(undo.previous), &previous); err != nil {
			t.Fatal(err)
		}
		record := &story{ID: 5, Title: "Go", Note: "two slots"}
		version, err := resource.undoVersion(ctx, record, previous)
		if err != nil {
			t.Fatal(err)
		}
		record.Note = "three slots"
		if _, same, err := resource.sameVersion(ctx, record, write{kind: writeUndo, values: previous, version: version.String()}); err != nil || same != undo.holds {
			t.Errorf("an undo of %s holds: %v (%v)", undo.previous, same, err)
		}
		record.Title = "Zig"
		if _, same, err := resource.sameVersion(ctx, record, write{kind: writeUndo, values: previous, version: version.String()}); err != nil || same {
			t.Errorf("an undo of %s overwrites a later change (%v)", undo.previous, err)
		}
	}
}

func nameOf(component schema.Component) string {
	var name string
	_ = json.Unmarshal(component.Props["name"], &name)

	return name
}

func TestAnItemsPositionFillsANullableOrderColumn(t *testing.T) {
	position, fits := positionOf(reflect.TypeFor[*int32](), 2)
	if !fits || position.Kind() != reflect.Pointer || position.Elem().Int() != 2 {
		t.Errorf("the position is %v, %v", position, fits)
	}
	if _, fits := positionOf(reflect.TypeFor[*int8](), 300); fits {
		t.Error("a position past the column's integer fits")
	}
}

func TestASaveLeavesOutWhatTheRecordHolds(t *testing.T) {
	type visit struct {
		ID       int64
		Title    string
		StartsAt time.Time
		EndsAt   *time.Time
		Tags     db.JSON[[]string]
		Views    int
	}
	starts := time.Date(2027, 3, 4, 11, 0, 0, 0, time.UTC)
	hanoi := starts.In(time.FixedZone("Hanoi", 7*60*60))
	r := &resource{model: rows.ModelOf[visit]()}
	record := &visit{ID: 1, Title: "Open house", StartsAt: starts, EndsAt: &starts, Views: 5}

	got := r.changedValues(record, db.Values{
		"title": "Open house", "starts_at": hanoi, "ends_at": &hanoi, "tags": record.Tags, "views": db.Raw("views + 1"),
	})
	if len(got) != 1 || got["views"] == nil {
		t.Errorf("the save writes %v", got)
	}
	got = r.changedValues(record, db.Values{"title": "Closed", "ends_at": (*time.Time)(nil)})
	if len(got) != 2 {
		t.Errorf("the save writes %v", got)
	}
}
