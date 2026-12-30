package conformance

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"maps"
	"os"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/internal/development"
)

type devMCPCase struct {
	Description string         `json:"description"`
	Tool        string         `json:"tool"`
	Persona     string         `json:"persona"`
	Arguments   map[string]any `json:"arguments"`
	Answer      jsontext.Value `json:"answer,omitzero"`
	Error       jsontext.Value `json:"error,omitzero"`
	Rust        *accepted      `json:"rust,omitzero"`
	Go          *accepted      `json:"go,omitzero"`
	PHP         *accepted      `json:"php,omitzero"`
}

// AssertDevMCPCases runs each case of the file at path, such as conformance/dev-mcp/cases.json, which
// every implementation answers the same, as a subtest. A case's persona, such as editor, is the user with
// the lowest key whose column holds it, and the user's key is the call's as. A build without the tag
// halogen_dev_mcp holds no docs, so it skips the cases that read them.
func AssertDevMCPCases[U auth.Authenticatable](t *testing.T, client *laraveltest.Client, path, column string) {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("the cases can't be read: %v", err)
	}
	var file struct {
		Schema      string           `json:"$schema"`
		Description string           `json:"description"`
		Cases       []jsontext.Value `json:"cases"`
	}
	if err := json.Unmarshal(data, &file, json.RejectUnknownMembers(true)); err != nil {
		t.Fatalf("%s holds no cases: %v", path, err)
	}
	if len(file.Cases) == 0 {
		t.Fatalf("%s holds no case", path)
	}
	for _, sent := range file.Cases {
		test, err := devMCPCaseOf(sent)
		if err != nil {
			t.Fatalf("%s isn't a case: %v", sent, err)
		}
		t.Run(test.Description, func(t *testing.T) {
			if development.Docs == nil && (test.Tool == "search-docs" || test.Tool == "read-doc") {
				t.Skip("build with -tags halogen_dev_mcp to read the docs")
			}
			arguments := maps.Clone(test.Arguments)
			if test.Persona != "" {
				arguments["as"] = firstOf[U](t, client.Context(), column, test.Persona).AuthIdentifier()
			}
			answer, err := halogentest.NewDevMCP(t, client).Call(test.Tool, arguments)
			want, what, actual := test.Answer, "answer", any(nil)
			switch {
			case err != nil && test.Error == nil:
				t.Fatalf("the tool refuses: %v", err)
			case err == nil && test.Error != nil:
				t.Fatalf("the tool answers %s, not an error", answer)
			case err != nil:
				want, what, actual = test.Error, "error", err.Error()
			default:
				if actual, err = contract.Decode(answer); err != nil {
					t.Fatal(err)
				}
			}
			wanted, err := contract.Decode(want)
			if err != nil {
				t.Fatal(err)
			}
			var problems []string
			match(wanted, actual, what, &problems)
			if len(problems) > 0 {
				t.Error(strings.Join(problems, "\n"))
			}
		})
	}
}

func devMCPCaseOf(sent jsontext.Value) (devMCPCase, error) {
	var test devMCPCase
	if err := json.Unmarshal(sent, &test, json.RejectUnknownMembers(true)); err != nil {
		return test, err
	}
	for _, accepted := range []*accepted{test.Rust, test.Go, test.PHP} {
		if accepted != nil && strings.TrimSpace(accepted.Note) == "" {
			return test, errors.New("it accepts a difference without a note")
		}
	}
	if test.Go == nil {
		return test, nil
	}
	whole, err := contract.Decode(sent)
	if err != nil {
		return test, err
	}
	for _, at := range slices.Sorted(maps.Keys(test.Go.Replace)) {
		with, err := contract.Decode(test.Go.Replace[at])
		if err != nil {
			return test, err
		}
		if err := replace(whole, at, with); err != nil {
			return test, err
		}
	}
	replaced, err := json.Marshal(whole)
	if err != nil {
		return test, err
	}
	test = devMCPCase{}

	return test, json.Unmarshal(replaced, &test)
}
