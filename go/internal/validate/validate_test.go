package validate_test

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"net/http/httptest"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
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

// The fields of a modal's body.
func sent(t *testing.T, body string) map[string]jsontext.Value {
	t.Helper()
	values, err := validate.Members(jsontext.Value(body))
	if err != nil {
		t.Fatal(err)
	}

	return values
}

// modal checks values as the modal of inputs, as the panel checks an action's, and fills an I with them.
func modal[I any](ctx context.Context, values map[string]jsontext.Value, inputs []bind.Input) (I, error) {
	var input I
	checked, err := validate.Check(ctx, validate.Form{Inputs: inputs, Operation: schema.OperationCreate, Values: values})
	if err == nil {
		err = checked.Into(&input)
	}

	return input, err
}

func TestAModalPassesOnWhatTheUserMayWriteAlone(t *testing.T) {
	body := `{"title":" Rust ","fee":500,"desk":"Opinion","tags":["go","rust"],"reviewed":false,"reviewer":"Ana","secret":"forged"}`
	input, err := modal[pitch](run("").Context(), sent(t, body), pitches(t))
	if err != nil {
		t.Fatal(err)
	}
	want := pitch{Title: "Rust", Tags: "go,rust", Stage: "pitch"}
	if input.Title != want.Title || input.Fee != nil || input.Desk != "" || input.Tags != want.Tags ||
		input.Reviewer != nil || input.Stage != want.Stage || input.Secret != "" {
		t.Errorf("the modal passes on %+v, not %+v", input, want)
	}
}

func TestAModalFailsUnderTheFieldsThatItRequires(t *testing.T) {
	inputs := pitches(t)
	_, err := modal[pitch](run("").Context(), sent(t, `{"title":"","reviewed":true}`), inputs)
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

	input, err := modal[pitch](run("").Context(), sent(t, `{"title":"Rust","tags":["go"],"reviewed":true,"reviewer":"Ana","fee":5}`), inputs)
	if err != nil {
		t.Fatal(err)
	}
	if input.Tags != "go" || input.Reviewer == nil || *input.Reviewer != "Ana" || input.Fee != nil {
		t.Errorf("the modal passes on %+v", input)
	}
}

type point struct {
	Lat float64 `json:"lat"`
	Lng float64 `json:"lng"`
}

func (p *point) Rules() validation.Rules {
	return validation.For(p, rule.Field(&p.Lat, rule.Required), rule.Field(&p.Lng, rule.Required))
}

type stop struct {
	Place *db.JSON[point] `json:"place"`
}

func TestTheErrorOfAnObjectsMemberIsTheFields(t *testing.T) {
	probe, s := bind.NewProbe[stop]()
	bound, err := form.New(form.NewCustomField(&s.Place, "MapPicker")).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for _, body := range []string{`{"place":{"lat":21.0245}}`, `{"place":{"lat":null,"lng":105.8532}}`} {
		_, err := modal[stop](run("").Context(), sent(t, body), bound.Inputs)
		invalid, ok := errors.AsType[*web.InputError](err)
		if !ok {
			t.Errorf("%s answers %v", body, err)
			continue
		}
		if len(invalid.Fields) != 1 || invalid.Fields[0].Field != "place" {
			t.Errorf("%s fails under %v, not the place alone", body, invalid.Fields)
		}
	}
}

func TestAPagesFormValidatesAsTheRecordsDoes(t *testing.T) {
	stored := schema.ResourceRecord{"title": jsontext.Value(`"Rust"`), "reviewed": jsontext.Value("true"), "reviewer": jsontext.Value(`"Ana"`)}
	ana, ctx := "Ana", run("").Context()
	save := func(asked *validate.Precognition, body string) (pitch, []string) {
		saved := pitch{Title: "Rust", Reviewed: true, Reviewer: &ana}
		values, err := validate.Values(run(body))
		if err != nil {
			t.Fatal(err)
		}
		checked, err := validate.Check(ctx, validate.Form{Inputs: pitches(t), Operation: schema.OperationEdit, Values: values, Stored: stored, Asked: asked})
		if err == nil {
			err = checked.Into(&saved)
		}
		invalid, ok := errors.AsType[*web.InputError](err)
		if err != nil && !ok {
			t.Fatal(err)
		}
		var failed []string
		if ok {
			for _, field := range invalid.Fields {
				failed = append(failed, field.Field)
			}
		}
		return saved, failed
	}

	// The form shows the reviewer of a pitch that the save leaves reviewed, and requires one.
	if _, failed := save(nil, `{"title":"","reviewer":null}`); !slices.Equal(failed, []string{"title", "reviewer"}) {
		t.Errorf("a save without its title and its reviewer fails on %v", failed)
	}
	if saved, failed := save(nil, `{"title":"Rust 2026","reviewer":"Linh"}`); failed != nil || saved.Title != "Rust 2026" || *saved.Reviewer != "Linh" || !saved.Reviewed {
		t.Errorf("the save leaves %+v, failing on %v", saved, failed)
	}

	asked := &validate.Precognition{Only: []string{"reviewer"}, Named: true}
	if _, failed := save(asked, `{"title":"","reviewer":null}`); !slices.Equal(failed, []string{"reviewer"}) {
		t.Errorf("a check of the reviewer alone fails on %v", failed)
	}
}

type invoice struct {
	Cents int64           `json:"cents"`
	Codes []string        `json:"codes"`
	Lines db.JSON[[]line] `json:"lines"`
}

type line struct {
	Cents int64 `json:"cents"`
}

func TestANumberKeepsEveryDigitAndEachTextOfAListIsCleaned(t *testing.T) {
	probe, v := bind.NewProbe[invoice]()
	bound, err := form.New(form.NewTextInput(&v.Cents), form.NewTagsInput(&v.Codes), form.NewRepeater(&v.Lines).Schema(func(l *line) []form.Component {
		return []form.Component{form.NewTextInput(&l.Cents)}
	})).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	values, err := validate.Values(run(`{"cents":9007199254740993,"codes":[" vat ","eu"],"lines":[{"cents":9007199254740993}]}`))
	if err != nil {
		t.Fatal(err)
	}
	input, err := modal[invoice](run("").Context(), values, bound.Inputs)
	if err != nil {
		t.Fatal(err)
	}
	if input.Cents != 9007199254740993 || !slices.Equal(input.Codes, []string{"vat", "eu"}) || !slices.Equal(input.Lines.V, []line{{9007199254740993}}) {
		t.Errorf("the modal passes on %+v", input)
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
	bound, err := form.New(form.NewSelect(&h.WriterID).Relationship(&h.Writer, &h.Writer.Name).Required()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	scoped := validate.WithChosen(run("").Context(), func(_ context.Context, field bind.Input) (validation.Rule, error) {
		if field.Related == nil {
			return field.Exists, nil
		}
		return reachable("3"), nil
	})

	_, err = modal[handover](scoped, sent(t, `{"writer_id":9}`), bound.Inputs)
	if invalid, ok := errors.AsType[*web.InputError](err); !ok || len(invalid.Fields) != 1 || invalid.Fields[0].Field != "writer_id" {
		t.Fatalf("a writer out of the user's reach answers %v", err)
	}
	input, err := modal[handover](scoped, sent(t, `{"writer_id":3}`), bound.Inputs)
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
	bound, err := form.New(form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType(func(w *writer) *string { return &w.Name }))).BindForm(probe)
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

func TestEachBlockChecksItsMorphsKeyAgainstItsOwnType(t *testing.T) {
	type pick struct {
		LeadType *string `json:"lead_type"`
		LeadID   *int64  `json:"lead_id"`

		Lead leadable `json:"lead,omitzero" model:"morph_to"`
	}
	type block struct {
		Type string         `json:"type"`
		Data jsontext.Value `json:"data"`
	}
	type rundown struct {
		Sections db.JSON[[]block] `json:"sections"`
	}
	probe, r := bind.NewProbe[rundown]()
	bound, err := form.New(form.NewBuilder(&r.Sections).Block(form.NewBuilderBlock("pick", func(p *pick) []form.Component {
		return []form.Component{form.NewMorphToSelect(&p.Lead, form.NewMorphToSelectType(func(w *writer) *string { return &w.Name }))}
	}))).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	ctx := validate.WithOffers(t.Context(), func(_ context.Context, of bind.MorphType, key string) (bool, error) {
		return of.Name == "writer" && key == "3", nil
	})
	picked := func(kind, key any) map[string]any {
		return map[string]any{"type": "pick", "data": map[string]any{"lead_type": kind, "lead_id": key}}
	}
	stored := schema.ResourceRecord{"sections": jsontext.Value(`[{"type":"pick","data":{"lead_type":"writer","lead_id":9}}]`)}
	for name, test := range map[string]struct {
		sections []any
		stored   schema.ResourceRecord
		invalid  string
	}{
		"a record that the type offers":         {[]any{picked("writer", 3.0)}, nil, ""},
		"another record":                        {[]any{picked("writer", 4.0)}, nil, "sections.0.data.lead_id"},
		"a type that the field doesn't offer":   {[]any{picked("writer", 3.0), picked("banner", 3.0)}, nil, "sections.1.data.lead_id"},
		"neither":                               {[]any{picked(nil, nil)}, nil, ""},
		"the record's own, which a block keeps": {[]any{picked("writer", 3.0), picked("writer", "9")}, stored, ""},
		"the record's key under another type":   {[]any{picked("banner", 9.0)}, stored, "sections.0.data.lead_id"},
	} {
		err := validate.Choices(ctx, bound.Inputs, map[string]any{"sections": test.sections}, test.stored)
		invalid, ok := errors.AsType[*web.InputError](err)
		if test.invalid == "" && err != nil || test.invalid != "" && (!ok || invalid.Fields[0].Field != test.invalid) {
			t.Errorf("%s answers %v", name, err)
		}
	}
}

func TestAnItemsChoiceIsCheckedByThePagesOwnSelect(t *testing.T) {
	type guest struct {
		Role string `json:"role"`
	}
	type gig struct {
		Guests db.JSON[[]guest] `json:"guests"`
	}
	probe, g := bind.NewProbe[gig]()
	bound, err := form.New(form.NewRepeater(&g.Guests).Schema(func(g *guest) []form.Component {
		of := func(role string) *form.Select {
			offered := []schema.SelectOption{{Value: role, Label: role}}
			return form.NewSelect(&g.Role).
				SearchResultsFunc(func(context.Context, string) ([]schema.SelectOption, error) { return offered, nil }).
				OptionLabelsFunc(func(context.Context, []string) ([]schema.SelectOption, error) { return offered, nil })
		}
		return []form.Component{of("member").HiddenOn(schema.OperationEdit), of("owner").HiddenOn(schema.OperationCreate)}
	})).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for operation, own := range map[schema.Operation]string{schema.OperationCreate: "member", schema.OperationEdit: "owner"} {
		for _, role := range []string{"member", "owner"} {
			values := sent(t, fmt.Sprintf(`{"guests":[{"role":%q}]}`, role))
			_, err := validate.Check(run("").Context(), validate.Form{Inputs: bound.Inputs, Operation: operation, Values: values})
			invalid, ok := errors.AsType[*web.InputError](err)
			if role == own && err != nil || role != own && (!ok || invalid.Fields[0].Field != "guests.0.role") {
				t.Errorf("%s on %s answers %v", role, operation, err)
			}
		}
	}
}

func TestAPrecognitiveRequestKeepsTheErrorsOfTheFieldsThatItNames(t *testing.T) {
	var invalid validation.Errors
	for _, path := range []string{"name", "members", "members.0.name", "members.1.name", "members.1.tags.0"} {
		invalid.Add(path, "It is invalid.")
	}
	for only, kept := range map[string][]string{
		"name":           {"name"},
		"members":        {"members", "members.0.name", "members.1.name", "members.1.tags.0"},
		"members.1.name": {"members.1.name"},
		"members.1.tags": {"members.1.tags.0"},
		"members.10":     nil,
	} {
		request := validate.Precognition{Only: []string{only}, Named: true}
		var got []string
		if err, ok := errors.AsType[*web.InputError](request.FailuresOf(&web.InputError{Fields: invalid})); ok {
			for _, field := range err.Fields {
				got = append(got, field.Field)
			}
		}
		if !slices.Equal(got, kept) {
			t.Errorf("a request that names %s keeps %v, not %v", only, got, kept)
		}
		if column, _, _ := strings.Cut(only, "."); !request.Validates(column) {
			t.Errorf("a request that names %s runs none of %s's rules", only, column)
		}
	}
}
