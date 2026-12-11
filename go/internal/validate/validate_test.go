package validate_test

import (
	"context"
	"errors"
	"net/http/httptest"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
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

// pitches returns the inputs of a modal over pitch: the fee hidden from
// the editor, the desk read-only to them, and the reviewer shown once the
// pitch is reviewed, which then requires one.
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

// run returns a run of a modal whose body is body, by the editor.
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
