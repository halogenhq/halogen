package validate_test

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"net/http/httptest"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type pitch struct {
	Title    string  `json:"title"`
	Fee      *int64  `json:"fee"`
	Desk     string  `json:"desk"`
	Tags     string  `json:"tags"`
	Reviewed bool    `json:"reviewed"`
	Reviewer *string `json:"reviewer"`
	Stage    string  `json:"stage"`
	Secret   string  `json:"secret"`
}

type editor struct{}

func (editor) AuthIdentifier() string    { return "1" }
func (editor) AuthPassword() string      { return "" }
func (editor) AuthRememberToken() string { return "" }

func denied() auth.Ability[editor] {
	return func(context.Context, *editor) error { return auth.Deny("No.") }
}

// The fee is hidden from the editor and the desk read-only to them, and a reviewed pitch requires its reviewer.
func pitches(t *testing.T) []bind.Input {
	t.Helper()
	probe, p := bind.NewProbe[pitch]()
	bound, err := form.New(
		form.NewTextInput(&p.Title).Required(),
		form.NewTextInput(&p.Fee).VisibleFor(denied),
		form.NewTextInput(&p.Desk).EditableFor(denied),
		form.NewSeparatedTagsInput(&p.Tags, ","),
		form.NewToggle(&p.Reviewed),
		form.NewTextInput(&p.Reviewer).VisibleWhen(form.Field(&p.Reviewed).IsTrue()).RequiredIf(&p.Reviewed, true),
		form.NewTextInput(&p.Stage).DefaultFunc(func(context.Context) (string, error) { return "pitch", nil }),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound.Inputs
}

func run(body string) *web.Request {
	request := httptest.NewRequest("POST", "/admin/posts/1/actions/pitch", strings.NewReader(body))
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Accept", "application/json")
	r := web.NewRequest(request)

	return r.WithContext(auth.WithUser(r.Context(), &editor{}))
}

func TestAModalPassesOnWhatTheUserMayWriteAlone(t *testing.T) {
	body := `{"title":" Rust ","fee":500,"desk":"Opinion","tags":["go","rust"],"reviewed":false,"reviewer":"Ana","secret":"forged"}`
	input, err := validate.Input[pitch](run(body), "", pitches(t))
	if err != nil {
		t.Fatal(err)
	}
	want := pitch{Title: "Rust", Tags: "go,rust", Stage: "pitch"}
	if input.Title != want.Title || input.Fee != nil || input.Desk != "" || input.Tags != want.Tags ||
		input.Reviewer != nil || input.Stage != want.Stage || input.Secret != "" {
		t.Errorf("the modal passes on %+v, not %+v", input, want)
	}
}

func TestABulkRunsModalIsValidatedAsItsInputWithTheErrorsUnderItsFields(t *testing.T) {
	inputs := pitches(t)
	_, err := validate.Input[pitch](run(`{"keys":["1"],"input":{"title":"","reviewed":true}}`), "input", inputs)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		t.Fatalf("an invalid modal answers %v", err)
	}
	var fields []string
	for _, field := range invalid.Fields {
		fields = append(fields, field.Field)
	}
	if strings.Join(fields, " ") != "title reviewer" {
		t.Errorf("the errors are under %v, not the title and the reviewer", fields)
	}

	input, err := validate.Input[pitch](run(`{"keys":["1"],"input":{"title":"Rust","tags":["go"],"reviewed":true,"reviewer":"Ana","fee":5}}`), "input", inputs)
	if err != nil {
		t.Fatal(err)
	}
	if input.Tags != "go" || input.Reviewer == nil || *input.Reviewer != "Ana" || input.Fee != nil {
		t.Errorf("the bulk modal passes on %+v", input)
	}
}

type writer struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type handover struct {
	WriterID int64   `json:"writer_id"`
	Writer   *writer `json:"writer,omitzero" model:"belongs_to"`
}

// The user reaches the record whose key is its text alone.
type reachable string

func (k reachable) Validate(_ context.Context, field validation.Field) error {
	if value, _ := field.Bound(); fmt.Sprint(value) != string(k) {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

func TestAModalsRelationshipSelectKeepsToTheRecordsThatItsContextLetsTheUserReach(t *testing.T) {
	probe, h := bind.NewProbe[handover]()
	bound, err := form.New(form.NewSelect(&h.WriterID).Relationship(&h.Writer, "name").Required()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	scoped := func(body string) *web.Request {
		r := run(body)
		return r.WithContext(validate.WithChosen(r.Context(), func(_ context.Context, field bind.Input) (validation.Rule, error) {
			if field.Related == nil {
				return field.Exists, nil
			}
			return reachable("3"), nil
		}))
	}

	_, err = validate.Input[handover](scoped(`{"writer_id":9}`), "", bound.Inputs)
	if invalid, ok := errors.AsType[*web.InputError](err); !ok || len(invalid.Fields) != 1 || invalid.Fields[0].Field != "writer_id" {
		t.Fatalf("a writer out of the user's reach answers %v", err)
	}
	input, err := validate.Input[handover](scoped(`{"writer_id":3}`), "", bound.Inputs)
	if err != nil || input.WriterID != 3 {
		t.Fatalf("a writer within the user's reach passes on %+v, %v", input, err)
	}
}

type leadable interface{ leadable() }

func (*writer) leadable() {}

type bulletin struct {
	LeadType *string `json:"lead_type"`
	LeadID   *int64  `json:"lead_id"`

	Lead leadable `json:"lead,omitzero" model:"morph_to"`
}

func TestAWriteChecksAMorphsKeyAgainstTheTypeThatItLeavesTheRecordWith(t *testing.T) {
	probe, b := bind.NewProbe[bulletin]()
	bound, err := form.New(form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType[writer]("name"))).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	ctx := validate.WithOffers(t.Context(), func(_ context.Context, of bind.MorphType, key string) (bool, error) {
		return of.Name == "writer" && key == "3", nil
	})
	stored := schema.ResourceRecord{"lead_type": jsontext.Value(`"writer"`), "lead_id": jsontext.Value("9")}
	for name, test := range map[string]struct {
		input  map[string]any
		stored schema.ResourceRecord
		valid  bool
	}{
		"a record that the type offers":         {map[string]any{"lead_type": "writer", "lead_id": 3.0}, nil, true},
		"another record":                        {map[string]any{"lead_type": "writer", "lead_id": 4.0}, nil, false},
		"a type that the field doesn't offer":   {map[string]any{"lead_type": "banner", "lead_id": 3.0}, nil, false},
		"a key without a type":                  {map[string]any{"lead_id": 3.0}, nil, false},
		"neither":                               {map[string]any{"lead_type": nil, "lead_id": nil}, nil, true},
		"the record's own, which isn't offered": {map[string]any{"lead_type": "writer", "lead_id": "9"}, stored, true},
		"a write that leaves both out":          {map[string]any{}, stored, true},
		"another key of the record's type":      {map[string]any{"lead_id": 3.0}, stored, true},
		"a type that leaves the key behind":     {map[string]any{"lead_type": nil}, stored, false},
	} {
		err := validate.Choices(ctx, bound.Inputs, test.input, test.stored)
		invalid, ok := errors.AsType[*web.InputError](err)
		if test.valid && err != nil || !test.valid && (!ok || invalid.Fields[0].Field != "lead_id") {
			t.Errorf("%s answers %v", name, err)
		}
	}
}
