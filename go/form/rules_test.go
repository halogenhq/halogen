package form_test

import (
	"context"
	"encoding/json/v2"
	"errors"
	"net/http/httptest"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

// fieldRules are an input's rules as the validator takes them.
type fieldRules struct {
	field any
	rules []validation.Rule
	label string
}

func (f fieldRules) FieldSpec() (any, []validation.Rule, string, string) {
	return f.field, f.rules, f.label, ""
}

// errorsOf validates body against the create rules of the form that build
// returns, as a resource validates a create, and returns the messages by
// field.
func errorsOf(t *testing.T, build func(s *story) *form.Form, body string) map[string][]string {
	t.Helper()
	bound, err := bindForm(t, build)
	if err != nil {
		t.Fatal(err)
	}
	scratch := reflect.ValueOf(new(story))
	var rules []validation.FieldRules
	for _, input := range bound.Inputs {
		rules = append(rules, fieldRules{field: input.Field.In(scratch), rules: input.RulesOn(halogen.OperationCreate, false), label: input.Attribute})
	}
	request := httptest.NewRequest("POST", "/stories", strings.NewReader(body))
	request.Header.Set("Content-Type", "application/json")
	err = web.NewRequest(request).ValidateInto(scratch.Interface(), rules...)
	messages := map[string][]string{}
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		for field, list := range invalid.Fields.All() {
			messages[field] = list
		}
	} else if err != nil {
		t.Fatal(err)
	}

	return messages
}

func TestLaravelsRulesOverAnotherFieldNameItByItsAttribute(t *testing.T) {
	build := func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).ProhibitedIf(&s.Published, true).Different(&s.Status),
			form.NewTextInput(&s.Status).Prohibits(&s.Words).Label("Desk status"),
			form.NewToggle(&s.Published),
			form.NewTextInput(&s.Words).ProhibitedUnless(&s.Status, "draft").Default(0),
		)
	}
	for body, want := range map[string]map[string][]string{
		`{"title":"Rust","published":false,"status":"pitch"}`: {},
		`{"title":"Rust","published":true}`:                   {"title": {"The title field is prohibited when published is true."}},
		`{"title":"draft","status":"draft"}`:                  {"title": {"The title field and desk status must be different."}},
		`{"status":"draft","words":120}`:                      {"status": {"The desk status field prohibits words from being present."}},
		`{"status":"pitch","words":0}`: {
			"status": {"The desk status field prohibits words from being present."},
			"words":  {"The words field is prohibited unless desk status is in draft."},
		},
	} {
		if got := errorsOf(t, build, body); !equalErrors(got, want) {
			t.Errorf("%s answers %v, not %v", body, got, want)
		}
	}

	same := errorsOf(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).Same(&s.Status).ValidationAttribute("headline"), form.NewTextInput(&s.Status))
	}, `{"title":"Rust","status":"Go"}`)
	if !slices.Equal(same["title"], []string{"The headline field must match status."}) {
		t.Errorf("a title unlike the status answers %v", same)
	}
}

func TestTheRequiredRulesOverOtherFieldsRequireAValueWhileAnyOfThemHolds(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).RequiredIf(&s.Status, "ready").RequiredWith(&s.Words).RequiredIfAccepted(&s.Published),
			form.NewTextInput(&s.Status).RequiredUnless(&s.Published, false).RequiredWithout(&s.Title),
			form.NewToggle(&s.Published),
			form.NewTextInput(&s.Words),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal([]any{bound.Inputs[0].Conditions.RequiredWhen, bound.Inputs[1].Conditions.RequiredWhen})
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"op":"or","exprs":[{"op":"eq","field":"status","value":"ready"},{"op":"filled","field":"words"},{"op":"isTrue","field":"published"}]},` +
		`{"op":"or","exprs":[{"op":"not","expr":{"op":"eq","field":"published","value":false}},{"op":"not","expr":{"op":"filled","field":"title"}}]}]`
	if !equalJSON(t, got, want) {
		t.Errorf("the required rules are\n%s\nnot\n%s", got, want)
	}
}

func TestAFieldsAttributeIsItsLabelButForAnInitialism(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).Label("SEO title"),
			form.NewTextInput(&s.Status).Label("Desk status"),
			form.NewTextInput(&s.Words).Label("Words").ValidationAttribute("word count"),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	var attributes []string
	for _, input := range bound.Inputs {
		attributes = append(attributes, input.Attribute)
	}
	if !slices.Equal(attributes, []string{"SEO title", "desk status", "word count"}) {
		t.Errorf("the attributes are %v", attributes)
	}
}

func TestAFieldForAPolicySaysSoAndBindsItsAbilities(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).VisibleFor(everyone),
			form.NewTextInput(&s.Status).EditableFor(everyone),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	title, status := bound.Inputs[0], bound.Inputs[1]
	if title.VisibleFor == nil || title.EditableFor != nil || status.EditableFor == nil || status.VisibleFor != nil {
		t.Error("the fields don't bind the abilities they name")
	}
	got, err := json.Marshal(bound.Schema.Components)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"component":"TextInput","label":"Title","name":"title","required":false,"visibleTo":true},` +
		`{"component":"TextInput","label":"Status","name":"status","required":false}]`
	if !equalJSON(t, got, want) {
		t.Errorf("the fields are\n%s\nnot\n%s", got, want)
	}
}

// everyone is an ability that allows every author.
func everyone() auth.Ability[author] {
	return func(context.Context, *author) error { return nil }
}

// equalErrors reports whether two maps of messages by field are alike.
func equalErrors(a, b map[string][]string) bool {
	if len(a) != len(b) {
		return false
	}
	for field, messages := range a {
		if !slices.Equal(messages, b[field]) {
			return false
		}
	}

	return true
}

func TestTextIsTrimmedAndStrippedBeforeItIsValidatedButAPasswordIsKeptAsTyped(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).Required().StripCharacters("*"),
			form.NewTextInput(&s.Status).Password(),
			form.NewTextInput(&s.Words).WithoutTrim().StripCharacters(",", "."),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	ctx := context.Background()
	title, status, words := bound.Inputs[0].Clean, bound.Inputs[1].Clean, bound.Inputs[2].Clean
	if got := title(ctx, " **Rust** "); got != "Rust" {
		t.Errorf("the title cleans to %q", got)
	}
	if status != nil {
		t.Error("a password cleans its value")
	}
	if got := words(ctx, " 1,000.5 "); got != " 10005 " {
		t.Errorf("the words clean to %q", got)
	}
	if got := title(ctx, 12); got != 12 {
		t.Errorf("a number cleans to %v", got)
	}
}

func TestAPanelWithoutTrimKeepsTheWhitespaceOfTheFieldsThatSayNothing(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title),
			form.NewTextInput(&s.Status).Trim(),
			form.NewTextInput(&s.Words).StripCharacters("*"),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	ctx := bind.WithFormDefaults(context.Background(), bind.FormDefaults{WithoutTrim: true})
	for i, clean := range []struct{ sent, want string }{{" Rust ", " Rust "}, {" Rust ", "Rust"}, {" *Rust* ", " Rust "}} {
		if got := bound.Inputs[i].Clean(ctx, clean.sent); got != clean.want {
			t.Errorf("field %d cleans %q to %q, not %q", i, clean.sent, got, clean.want)
		}
	}
	if got := bound.Inputs[0].Clean(context.Background(), " Rust "); got != "Rust" {
		t.Errorf("outside the panel, the title cleans to %q", got)
	}
}

func TestATextInputAllowsOnlyOneOfItsValuesOrNoneOfThose(t *testing.T) {
	build := func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Status).OneOf("draft", "ready"),
			form.NewTextInput(&s.Title).NotOneOf("feed", "admin"),
		)
	}
	for body, want := range map[string]map[string][]string{
		`{"status":"draft","title":"Rust"}`: {},
		`{"status":"gone","title":"feed"}`: {
			"status": {"The selected status is invalid."},
			"title":  {"The selected title is invalid."},
		},
	} {
		if got := errorsOf(t, build, body); !equalErrors(got, want) {
			t.Errorf("%s answers %v, not %v", body, got, want)
		}
	}
}

func TestANumberComparesWithAnotherFieldAndStepsByItsMultiple(t *testing.T) {
	build := func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Words).GT(&s.AuthorID).MultipleOf(5),
			form.NewTextInput(&s.AuthorID),
		)
	}
	for body, want := range map[string]map[string][]string{
		`{"words": 10, "author_id": 5}`: {},
		`{"words": 4, "author_id": 5}`: {
			"words": {"The words field must be a multiple of 5.", "The words field must be greater than 5."},
		},
	} {
		if got := errorsOf(t, build, body); !equalErrors(got, want) {
			t.Errorf("%s answers %v, not %v", body, got, want)
		}
	}
	bound, err := bindForm(t, build)
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 0)["step"]; got != 5.0 {
		t.Errorf("the input steps by %v", got)
	}
}

func TestARuleThatItsColumnCantTakeKeepsThePanelFromBooting(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).GT(&s.Words),
			form.NewTextInput(&s.Words).LT(&s.Status),
			form.NewTextInput(&s.Status).CurrentPassword(),
			form.NewTextInput(&s.AuthorID).ExistsIn[author]("slug"),
		)
	})
	for _, want := range []string{
		"the title field is text, which GT compares as a number",
		"LT compares it with the status column, which isn't a number",
		"the status field takes the current password without masking it: call Password",
		"form_test.author has no slug column for its exists rule",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the panel boots with %v, not %q", err, want)
		}
	}
}
