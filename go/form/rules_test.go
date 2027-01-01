package form_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http/httptest"
	"os"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type fieldRules struct {
	field any
	rules []validation.Rule
	label string
}

func (f fieldRules) FieldSpec() (any, []validation.Rule, string, string) {
	return f.field, f.rules, f.label, ""
}

func errorsOf[M any](t *testing.T, build func(m *M) *form.Form, body string) map[string][]string {
	t.Helper()
	bound, err := bindForm(t, build)
	if err != nil {
		t.Fatal(err)
	}
	scratch := reflect.ValueOf(new(M))
	var rules []validation.FieldRules
	for _, input := range bound.Inputs {
		rules = append(rules, fieldRules{field: input.Field.In(scratch), rules: validate.WithMessages(input.RulesOn(schema.OperationCreate, false), input.MessagesIn(t.Context())), label: input.Attribute})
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

type comparison struct {
	Text         *string          `json:"text"`
	Number       *float64         `json:"number"`
	Decimal      *numeric.Decimal `json:"decimal"`
	OtherText    *string          `json:"other_text"`
	OtherNumber  *float64         `json:"other_number"`
	OtherDecimal *numeric.Decimal `json:"other_decimal"`
}

func comparing[V, O form.Scalar](ruleName string, field *V, other *O) *form.Form {
	input := form.NewTextInput(field)
	if ruleName == "same" {
		input.Same(other)
	} else {
		input.Different(other)
	}

	return form.New(input, form.NewTextInput(other))
}

func comparingWith[V form.Scalar](ruleName string, field *V, otherKind string, m *comparison) *form.Form {
	switch otherKind {
	case "number":
		return comparing(ruleName, field, &m.OtherNumber)
	case "decimal":
		return comparing(ruleName, field, &m.OtherDecimal)
	}

	return comparing(ruleName, field, &m.OtherText)
}

func TestARuleOverAnotherFieldAnswersTheSharedCases(t *testing.T) {
	type compared struct {
		Kind  string         `json:"kind"`
		Value jsontext.Value `json:"value"`
	}
	var vectors struct {
		Cases []struct {
			Name   string   `json:"name"`
			Rule   string   `json:"rule"`
			Field  compared `json:"field"`
			Other  compared `json:"other"`
			Passes bool     `json:"passes"`
		} `json:"cases"`
	}
	file, err := os.ReadFile("../../conformance/vectors/rule-cases.json")
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	for _, c := range vectors.Cases {
		sent := map[string]jsontext.Value{c.Field.Kind: c.Field.Value}
		if c.Other.Value != nil {
			sent["other_"+c.Other.Kind] = c.Other.Value
		}
		body, err := json.Marshal(sent)
		if err != nil {
			t.Fatal(err)
		}
		got := errorsOf(t, func(m *comparison) *form.Form {
			switch c.Field.Kind {
			case "number":
				return comparingWith(c.Rule, &m.Number, c.Other.Kind, m)
			case "decimal":
				return comparingWith(c.Rule, &m.Decimal, c.Other.Kind, m)
			}
			return comparingWith(c.Rule, &m.Text, c.Other.Kind, m)
		}, string(body))
		if (len(got) == 0) != c.Passes {
			t.Errorf("%s: %s: %s answers %v", c.Rule, c.Name, body, got)
		}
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

func everyone() auth.Ability[author] {
	return func(context.Context, *author) error { return nil }
}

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

func TestTheBoundsOfAnAmountInMinorUnitsReadAsAmounts(t *testing.T) {
	build := func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Words).MinorUnits().MinValue(1000).MaxValue(500000).MultipleOf(5).GT(&s.AuthorID).Money("USD").
				ValidationMessage(form.RuleKindMaxValue, "At most :max."),
			form.NewTextInput(&s.AuthorID),
		)
	}
	for body, want := range map[string]map[string][]string{
		`{"words": 1999, "author_id": 5}`: {"words": {"The words field must be a multiple of 0.05 USD."}},
		`{"words": 995, "author_id": 1999}`: {
			"words": {"The words field must be at least 10.00 USD.", "The words field must be greater than 19.99 USD."},
		},
		`{"words": 500005, "author_id": 5}`: {"words": {"At most 5000.00 USD."}},
	} {
		if got := errorsOf(t, build, body); !equalErrors(got, want) {
			t.Errorf("%s answers %v, not %v", body, got, want)
		}
	}
	bound, err := bindForm(t, build)
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Inputs[0].Describes; got != "An amount in the smallest unit of USD: 1999 is 19.99 USD." {
		t.Errorf("a program reads %q", got)
	}
}

func TestAnAmountTakesItsCurrencyFromAnotherField(t *testing.T) {
	build := func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title),
			form.NewTextInput(&s.Words).Money("USD").MoneyFrom(&s.Title).MinorUnits().MinValue(0),
		)
	}
	want := map[string][]string{"words": {"The words field must be at least 0."}}
	if got := errorsOf(t, build, `{"title": "JPY", "words": -1}`); !equalErrors(got, want) {
		t.Errorf("a negative amount answers %v, not %v", got, want)
	}
	bound, err := bindForm(t, build)
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 1)["currencyFrom"]; got != "title" {
		t.Errorf("the input reads its currency from %v", got)
	}
	if got := bound.Inputs[1].Describes; got != "An amount in the smallest unit of the currency in `title`: 1999 is 19.99 USD." {
		t.Errorf("a program reads %q", got)
	}

	for problem, build := range map[string]func(s *story) *form.Form{
		"the words field takes the currency of its amount from title, which no field of the form writes": func(s *story) *form.Form {
			return form.New(form.NewTextInput(&s.Words).MoneyFrom(&s.Title))
		},
		"keep a bound of zero alone": func(s *story) *form.Form {
			return form.New(form.NewTextInput(&s.Title), form.NewTextInput(&s.Words).Money("USD").MoneyFrom(&s.Title).MinorUnits().MinValue(1000))
		},
	} {
		if _, err := bindForm(t, build); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the panel boots with %v, not %q", err, problem)
		}
	}
}

func TestARichEditorLimitsItsTextAndNotItsMarkup(t *testing.T) {
	build := func(s *story) *form.Form {
		return form.New(form.NewRichEditor(&s.Title).MinLength(3).MaxLength(5))
	}
	for body, want := range map[string]map[string][]string{
		`{"title": "<p><strong>Hello</strong></p>"}`: {},
		`{"title": "<p>Hi</p>"}`:                     {"title": {"The title field must be at least 3 characters."}},
		`{"title": "<p>Hello!</p>"}`:                 {"title": {"The title field must not be greater than 5 characters."}},
	} {
		if got := errorsOf(t, build, body); !equalErrors(got, want) {
			t.Errorf("%s answers %v, not %v", body, got, want)
		}
	}
	bound, err := bindForm(t, build)
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Inputs[0].Describes; got != "Between 3 and 5 characters of text, without the markup." {
		t.Errorf("a program reads %q", got)
	}
}

func TestAMessageReplacesTheOneOfItsKindOfTextRule(t *testing.T) {
	for kind, test := range map[form.RuleKind]struct {
		rule func(input *form.TextInput) *form.TextInput
		fail string
	}{
		form.RuleKindAlpha:           {(*form.TextInput).Alpha, "Pho 24"},
		form.RuleKindAlphaNum:        {(*form.TextInput).AlphaNum, "Rust-2026"},
		form.RuleKindAlphaDash:       {(*form.TextInput).AlphaDash, "rust lang"},
		form.RuleKindASCII:           {(*form.TextInput).ASCII, "Phở"},
		form.RuleKindNotRegex:        {func(i *form.TextInput) *form.TextInput { return i.NotRegex(`\d`) }, "Rust 2"},
		form.RuleKindStartsWith:      {func(i *form.TextInput) *form.TextInput { return i.StartsWith("https://") }, "http://live"},
		form.RuleKindEndsWith:        {func(i *form.TextInput) *form.TextInput { return i.EndsWith(".vn") }, "forge.com"},
		form.RuleKindDoesntStartWith: {func(i *form.TextInput) *form.TextInput { return i.DoesntStartWith("admin") }, "admin-rust"},
		form.RuleKindDoesntEndWith:   {func(i *form.TextInput) *form.TextInput { return i.DoesntEndWith(".exe") }, "setup.exe"},
		form.RuleKindUUID:            {(*form.TextInput).UUID, "7c9e"},
		form.RuleKindULID:            {(*form.TextInput).ULID, "01ARZ3"},
		form.RuleKindMACAddress:      {(*form.TextInput).MACAddress, "00:1A"},
		form.RuleKindIP:              {(*form.TextInput).IP, "10.0.0"},
		form.RuleKindIPv4:            {(*form.TextInput).IPv4, "::1"},
		form.RuleKindIPv6:            {(*form.TextInput).IPv6, "10.0.0.1"},
		form.RuleKindJSON:            {(*form.TextInput).JSON, "{a"},
		form.RuleKindHexColor:        {(*form.TextInput).HexColor, "f59e0b"},
	} {
		got := errorsOf(t, func(s *story) *form.Form {
			return form.New(test.rule(form.NewTextInput(&s.Title)).ValidationMessage(kind, "Not this."))
		}, `{"title":"`+test.fail+`"}`)
		if !slices.Equal(got["title"], []string{"Not this."}) {
			t.Errorf("%s answers %q with %v", kind, test.fail, got["title"])
		}
	}
}

func TestExistsInWhereResolvesTheRelatedProbeColumn(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.AuthorID).ExistsInWhere(
			func(a *author) *int64 { return &a.ID },
			func(query *model.Builder[author]) *model.Builder[author] { return query.WhereNotNull("name") },
		))
	})
	if err != nil {
		t.Fatal(err)
	}
}

func TestARuleThatItsColumnCantTakeKeepsThePanelFromBooting(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).GT(&s.Words),
			form.NewTextInput(&s.Words).LT(&s.Status),
			form.NewTextInput(&s.Status).CurrentPassword(),
			form.NewTextInput(&s.AuthorID).ExistsIn(func(*author) *string { return new(string) }),
			form.NewTextInput(&s.AuthorID).MinorUnits(),
		)
	})
	for _, want := range []string{
		"the title field is text, which GT compares as a number",
		"LT compares it with the status column, which isn't a number",
		"the status field takes the current password without masking it: call Password",
		"a field of type string isn't a column of author",
		"the author_id field has MinorUnits without a currency, whose digits the amount needs: call Money too",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the panel boots with %v, not %q", err, want)
		}
	}
}

func TestEachTextRuleSetterAddsItsRule(t *testing.T) {
	for name, test := range map[string]struct {
		field func(s *story) form.Component
		fail  string
		want  string
	}{
		"Alpha":           {func(s *story) form.Component { return form.NewTextInput(&s.Title).Alpha() }, "Pho 24", "The title field must only contain letters."},
		"AlphaNum":        {func(s *story) form.Component { return form.NewTextInput(&s.Title).AlphaNum() }, "Rust-2026", "The title field must only contain letters and numbers."},
		"AlphaDash":       {func(s *story) form.Component { return form.NewTextInput(&s.Title).AlphaDash() }, "rust lang", "The title field must only contain letters, numbers, dashes, and underscores."},
		"StartsWith":      {func(s *story) form.Component { return form.NewTextInput(&s.Title).StartsWith("https://", "rtmps://") }, "http://live", "The title field must start with one of the following: https://, rtmps://."},
		"EndsWith":        {func(s *story) form.Component { return form.NewTextInput(&s.Title).EndsWith(".vn") }, "forge.com", "The title field must end with one of the following: .vn."},
		"DoesntStartWith": {func(s *story) form.Component { return form.NewTextInput(&s.Title).DoesntStartWith("admin") }, "admin-rust", "The title field must not start with one of the following: admin."},
		"DoesntEndWith":   {func(s *story) form.Component { return form.NewTextInput(&s.Title).DoesntEndWith(".exe") }, "setup.exe", "The title field must not end with one of the following: .exe."},
		"NotRegex":        {func(s *story) form.Component { return form.NewTextInput(&s.Title).NotRegex(`\d`) }, "Rust 2", "The title field format is invalid."},
		"ASCII":           {func(s *story) form.Component { return form.NewTextInput(&s.Title).ASCII() }, "Phở", "The title field must only contain single-byte alphanumeric characters and symbols."},
		"ULID":            {func(s *story) form.Component { return form.NewTextInput(&s.Title).ULID() }, "01ARZ3", "The title field must be a valid ULID."},
		"MACAddress":      {func(s *story) form.Component { return form.NewTextInput(&s.Title).MACAddress() }, "00:1A", "The title field must be a valid MAC address."},
		"JSON":            {func(s *story) form.Component { return form.NewTextarea(&s.Title).JSON() }, `{a`, "The title field must be a valid JSON string."},
		"HexColor":        {func(s *story) form.Component { return form.NewTextInput(&s.Title).HexColor() }, "f59e0b", "The title field must be a valid hexadecimal color."},
		"Length":          {func(s *story) form.Component { return form.NewMarkdownEditor(&s.Title).Length(4) }, "Go", "The title field must be at least 4 characters."},
	} {
		got := errorsOf(t, func(s *story) *form.Form { return form.New(test.field(s)) }, `{"title":"`+strings.ReplaceAll(test.fail, `"`, `\"`)+`"}`)
		if !slices.Contains(got["title"], test.want) {
			t.Errorf("%s answers %q with %v, not %q", name, test.fail, got["title"], test.want)
		}
	}
}

func TestATextInputSendsThePatternsOfItsTextRules(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).AlphaDash(), form.NewTextInput(&s.Status).Alpha().MaxLength(20).HexColor())
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(bound.Schema.Components[0].Props["pattern"]); got != `"^[\\p{L}\\p{M}\\p{N}_\\-]+$"` {
		t.Errorf("an alpha dash input's pattern is %s", got)
	}
	if got := string(bound.Schema.Components[1].Props["pattern"]); !strings.Contains(got, `(?=(?:^[\\p{L}\\p{M}]+$)$)`) || !strings.HasSuffix(got, `.*"`) {
		t.Errorf("an input of two patterns sends %s", got)
	}
	if _, err := bindForm(t, func(s *story) *form.Form { return form.New(form.NewTextarea(&s.Title).NotRegex("(")) }); err == nil || !strings.Contains(err.Error(), `the pattern "(" doesn't compile`) {
		t.Errorf("a pattern that doesn't compile fails with %v", err)
	}
	if _, err := bindForm(t, func(s *story) *form.Form { return form.New(form.NewTextInput(&s.Words).Alpha().StartsWith("1")) }); err == nil || !strings.Contains(err.Error(), "the words field is a number, which Alpha and StartsWith can't check") {
		t.Errorf("a text rule on a number fails with %v", err)
	}
}

func TestABooleanFieldRefusesTheTextThatTheBinderTakesForABoolean(t *testing.T) {
	build := func(s *story) *form.Form { return form.New(form.NewToggle(&s.Published)) }
	for body, refused := range map[string]bool{
		`{"published":true}`: false, `{"published":"1"}`: false, `{"published":"false"}`: false,
		`{"published":"on"}`: true, `{"published":"yes"}`: true,
	} {
		if got := errorsOf(t, build, body); (len(got["published"]) > 0) != refused {
			t.Errorf("%s gives %v", body, got)
		}
	}
}
