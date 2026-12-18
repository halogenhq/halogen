package conformance

import (
	"encoding/json/jsontext"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/contract"
)

func problemsOf(t *testing.T, want, actual string) []string {
	t.Helper()
	wanted, err := contract.Decode([]byte(want))
	if err != nil {
		t.Fatal(err)
	}
	got, err := contract.Decode([]byte(actual))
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

func TestACaptureInContainsTakesTheItemThatMatches(t *testing.T) {
	want, err := contract.Decode([]byte(`{"$contains": [{"id": {"$capture": "shared"}, "shared": true, "$etc": true}]}`))
	if err != nil {
		t.Fatal(err)
	}
	actual, err := contract.Decode([]byte(`[{"id": "a", "shared": false}, {"id": "b", "shared": true}]`))
	if err != nil {
		t.Fatal(err)
	}
	captured := map[string]any{}
	capture(want, actual, captured)
	if captured["shared"] != "b" {
		t.Errorf("captured %v", captured)
	}
}

func TestACapturedTextIsKeptByItsName(t *testing.T) {
	want := `{"plainText": {"$capture": "token"}, "$etc": true}`
	if problems := problemsOf(t, want, `{"plainText": "halogen_1", "token": {}}`); len(problems) > 0 {
		t.Errorf("got %q, want no problems", problems)
	}
	if problems := problemsOf(t, want, `{"plainText": {}}`); len(problems) != 1 {
		t.Errorf("got %q for an object", problems)
	}
	captured := map[string]any{}
	capture(map[string]any{"plainText": map[string]any{"$capture": "token"}}, map[string]any{"plainText": "halogen_1"}, captured)
	if captured["token"] != "halogen_1" {
		t.Errorf("captured %v", captured)
	}
	if text := filled("Bearer {token}, {other}", captured); text != "Bearer halogen_1, {other}" {
		t.Errorf("the header is %q", text)
	}
}

func TestACapturedNumberStaysOneInALaterBody(t *testing.T) {
	if problems := problemsOf(t, `{"version": {"$capture": "read"}}`, `{"version": 3}`); len(problems) > 0 {
		t.Errorf("got %q, want no problems", problems)
	}
	captured := map[string]any{}
	capture(map[string]any{"version": map[string]any{"$capture": "read"}}, map[string]any{"version": 3.0}, captured)
	if path := filled("/posts/{read}", captured); path != "/posts/3" {
		t.Errorf("the path is %q", path)
	}
	want := `{"version": 3, "note": "at 3"}`
	if body := filledJSON(`{"version": "{read}", "note": "at {read}"}`, captured); body != want {
		t.Errorf("the body is %s, want %s", body, want)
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
	expected, _ := contract.Decode([]byte(`[{"name": "a", "form": {"components": [{"label": "Title"}]}}]`))
	actual, _ := contract.Decode([]byte(`[{"name": "a", "form": {"components": [{"label": "Name"}]}}]`))
	if at, differs := difference(expected, actual, ""); !differs || at != "/0/form/components/0/label" {
		t.Errorf("got %q, want /0/form/components/0/label", at)
	}
	if _, differs := difference(expected, expected, ""); differs {
		t.Error("a value differs from itself")
	}
}

func TestAStreamIsItsChunksUntilDone(t *testing.T) {
	chunks, err := readStream("data: {\"type\":\"start\"}\n\ndata: {\"type\":\"finish-step\"}\n\ndata: [DONE]\n\n")
	if err != nil || len(chunks) != 2 || chunks[1] != `{"type":"finish-step"}` {
		t.Fatalf("the stream reads as %v: %v", chunks, err)
	}
	for body, want := range map[string]string{
		"data: {\"type\":\"start\"}\n\n":  "[DONE]",
		"data: [DONE]\n\ndata: {}\n\n":    "after",
		"event: ping\n\ndata: [DONE]\n\n": "no data:",
	} {
		if _, err := readStream(body); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%q reads with %v", body, err)
		}
	}
}
