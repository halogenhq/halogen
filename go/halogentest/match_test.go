package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"testing"
)

func problemsOf(t *testing.T, want, actual string) []string {
	t.Helper()
	wanted, err := decode([]byte(want))
	if err != nil {
		t.Fatal(err)
	}
	got, err := decode([]byte(actual))
	if err != nil {
		t.Fatal(err)
	}
	var problems []string
	match(wanted, got, "props", &problems)

	return problems
}

func TestAnyAndEtcLoosenTheMatch(t *testing.T) {
	if problems := problemsOf(t, `{"a": "$any", "$etc": true}`, `{"a": [1], "b": 2}`); len(problems) > 0 {
		t.Errorf("got %q, want no problems", problems)
	}
	want := []string{"props.a is 2, not 1", "props.b is unexpected: 3"}
	if problems := problemsOf(t, `{"a": 1}`, `{"a": 2, "b": 3}`); !slices.Equal(problems, want) {
		t.Errorf("got %q, want %q", problems, want)
	}
	want = []string{"props is [1], not [1,2]"}
	if problems := problemsOf(t, `[1, 2]`, `[1]`); !slices.Equal(problems, want) {
		t.Errorf("got %q, want %q", problems, want)
	}
}

func TestContainsAsksForSomeItemsOfAList(t *testing.T) {
	want := `{"$contains": [{"name": "b", "$etc": true}]}`
	if problems := problemsOf(t, want, `[{"name": "a"}, {"name": "b", "label": "B"}]`); len(problems) > 0 {
		t.Errorf("got %q, want no problems", problems)
	}
	if problems := problemsOf(t, want, `[{"name": "a"}]`); !slices.Equal(problems, []string{`props holds no {"$etc":true,"name":"b"}`}) {
		t.Errorf("got %q for a list without it", problems)
	}
	if problems := problemsOf(t, want, `{}`); len(problems) != 1 {
		t.Errorf("got %q for an object", problems)
	}
}

func TestACapturedTextIsKeptByItsName(t *testing.T) {
	want := `{"plainText": {"$capture": "token"}, "$etc": true}`
	if problems := problemsOf(t, want, `{"plainText": "halogen_1", "token": {}}`); len(problems) > 0 {
		t.Errorf("got %q, want no problems", problems)
	}
	if problems := problemsOf(t, want, `{"plainText": 1}`); len(problems) != 1 {
		t.Errorf("got %q for a number", problems)
	}
	captured := map[string]string{}
	capture(map[string]any{"plainText": map[string]any{"$capture": "token"}}, map[string]any{"plainText": "halogen_1"}, captured)
	if captured["token"] != "halogen_1" {
		t.Errorf("captured %v", captured)
	}
	if text := filled("Bearer {token}, {other}", captured); text != "Bearer halogen_1, {other}" {
		t.Errorf("the header is %q", text)
	}
}

func TestAnAbsentKeyHasNoValue(t *testing.T) {
	if problems := problemsOf(t, `{"a": "$absent", "$etc": true}`, `{"b": 1}`); len(problems) > 0 {
		t.Errorf("got %q, want no problems", problems)
	}
	want := []string{"props.a is null, not absent"}
	if problems := problemsOf(t, `{"a": "$absent", "$etc": true}`, `{"a": null}`); !slices.Equal(problems, want) {
		t.Errorf("got %q, want %q", problems, want)
	}
}

func TestGoTakesItsAcceptedDifference(t *testing.T) {
	response := expected{
		Status: 200,
		Props:  jsontext.Value(`{"count": 1}`),
		Go: &accepted{
			Replace: map[string]jsontext.Value{"/props/count": jsontext.Value("2")},
			Note:    "Why.",
		},
		Rust: &accepted{
			Replace: map[string]jsontext.Value{"/props/count": jsontext.Value("3")},
			Note:    "Why not.",
		},
	}
	replaced, err := response.expected()
	if err != nil {
		t.Fatal(err)
	}
	if got := string(replaced.Props); got != `{"count":2}` {
		t.Errorf("got the props %s, want Go's count", got)
	}
}

func TestTheFirstDifferenceIsAJSONPointer(t *testing.T) {
	expected, _ := decode([]byte(`[{"name": "a", "form": {"components": [{"label": "Title"}]}}]`))
	actual, _ := decode([]byte(`[{"name": "a", "form": {"components": [{"label": "Name"}]}}]`))
	if at, differs := difference(expected, actual, ""); !differs || at != "/0/form/components/0/label" {
		t.Errorf("got %q, want /0/form/components/0/label", at)
	}
	if _, differs := difference(expected, expected, ""); differs {
		t.Error("a value differs from itself")
	}
}

func TestTheContractDescribesAPageByItsComponent(t *testing.T) {
	definition, err := PageDefinition("Halogen/Resources/Index")
	if err != nil {
		t.Fatal(err)
	}
	if definition != "pages.schema.json#/$defs/ResourcesIndexProps" {
		t.Errorf("got %s for the list", definition)
	}
	if definition, _ := PageDefinition("Reports/Show"); definition != DefinitionHostPageProps {
		t.Errorf("got %s for a host's page", definition)
	}
	if err := Validate(DefinitionValidationErrors, []byte(`{"title": "The title is required."}`)); err != nil {
		t.Error(err)
	}
	if err := Validate(DefinitionValidationErrors, []byte(`{"title": 1}`)); err == nil {
		t.Error("a number passes as a message")
	}
	if err := ValidatePartialPage("Halogen/Resources/Index", []byte(`{"canCreate": true}`)); err != nil {
		t.Error(err)
	}
	if err := ValidatePartialPage("Halogen/Resources/Index", []byte(`{"unknown": true}`)); err == nil {
		t.Error("a partial reload passes with a prop that the page doesn't have")
	}
}

func TestAPageIsCheckedWithoutTheFrameworksProps(t *testing.T) {
	reload := func(props string) *page {
		var decoded map[string]jsontext.Value
		if err := json.Unmarshal([]byte(props), &decoded); err != nil {
			t.Fatal(err)
		}
		return &page{Component: "Halogen/Resources/Index", Props: decoded}
	}
	if problems := checkPage(reload(`{"canCreate": true, "errors": {"name": "The name field is required."}, "head": []}`), true); len(problems) > 0 {
		t.Errorf("got %q, want the errors and the head left to the framework", problems)
	}
	if problems := checkPage(reload(`{"canCreate": true, "unknown": true}`), true); len(problems) == 0 {
		t.Error("a prop that the page doesn't have passes")
	}
	if problems := checkPage(reload(`{"canCreate": true, "errors": {"name": 1}}`), true); len(problems) == 0 {
		t.Error("the errors pass with a number as a message")
	}
}
