package halogentest

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"maps"
	"os"
	"slices"
	"strings"
	"testing"

	"github.com/santhosh-tekuri/jsonschema/v6"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/devmcp"
)

// DevMCP is an application's development server, halogen:mcp, as a test calls it, without its
// transport or its build tag. Each answer is checked against what its tool says of it and against
// the contract.
type DevMCP struct {
	t      testing.TB
	client *laraveltest.Client
}

// NewDevMCP returns the development server of client's application:
//
//	server := halogentest.NewDevMCP(t, client)
//	posts, err := server.Call("describe-resource", map[string]any{"panel": "admin", "resource": "posts"})
func NewDevMCP(t testing.TB, client *laraveltest.Client) *DevMCP {
	return &DevMCP{t: t, client: client}
}

// ToolNames returns the names of the tools that the server lists: none where APP_ENV is neither
// local nor testing.
func (s *DevMCP) ToolNames() []string {
	names := []string{}
	if devmcp.IsOpen(s.client.Context()) {
		for _, tool := range devmcp.Define().Tools {
			names = append(names, tool.Name)
		}
	}

	return names
}

// Call calls the tool name with arguments and returns its answer, or the error that it tells the
// agent. It fails the test when the server has no such tool, or its answer isn't what the tool says
// of it.
func (s *DevMCP) Call(name string, arguments map[string]any) (jsontext.Value, error) {
	s.t.Helper()
	tool, ok := devmcp.Find(name)
	if !ok {
		s.t.Fatalf("the development server has no tool %s", name)
	}
	sent, err := json.Marshal(arguments)
	if err != nil {
		s.t.Fatalf("the arguments of %s: %v", name, err)
	}
	answer, err := tool.Call(s.client.Context(), sent)
	if err != nil {
		return nil, err
	}
	if err := checkToolAnswer(tool, answer); err != nil {
		s.t.Errorf("%s answers what it doesn't describe: %v", name, err)
	}

	return answer, nil
}

func checkToolAnswer(tool devmcp.Tool, answer jsontext.Value) error {
	described, err := jsonschema.UnmarshalJSON(bytes.NewReader(tool.OutputSchema))
	if err != nil {
		return err
	}
	compiler := jsonschema.NewCompiler()
	compiler.UseLoader(jsonschema.SchemeURLLoader{})
	url := "https://halogenhq.dev/dev-mcp/" + tool.Name + ".json"
	if err := compiler.AddResource(url, described); err != nil {
		return err
	}
	compiled, err := compiler.Compile(url)
	if err != nil {
		return err
	}
	instance, err := jsonschema.UnmarshalJSON(bytes.NewReader(answer))
	if err != nil {
		return err
	}
	if err := compiled.Validate(instance); err != nil {
		return err
	}
	var held struct {
		Schema jsontext.Value `json:"schema"`
	}
	if err := json.Unmarshal(answer, &held); err != nil || held.Schema == nil {
		return err
	}

	return Validate("schema.schema.json#/$defs/Resource", held.Schema)
}

type devMCPCase struct {
	Description string         `json:"description"`
	Tool        string         `json:"tool"`
	Persona     string         `json:"persona"`
	Arguments   map[string]any `json:"arguments"`
	Answer      jsontext.Value `json:"answer,omitzero"`
	Error       jsontext.Value `json:"error,omitzero"`
	Rust        *accepted      `json:"rust,omitzero"`
	Go          *accepted      `json:"go,omitzero"`
}

// AssertCases runs each case of the file at path, such as conformance/dev-mcp/cases.json, which
// every edition answers the same, as a subtest. A case's persona, such as editor, is the user with
// the lowest key whose column holds it, and the user's key is the call's as.
func (s *DevMCP) AssertCases[U auth.Authenticatable](t *testing.T, path, column string) {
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
			arguments := maps.Clone(test.Arguments)
			if test.Persona != "" {
				arguments["as"] = firstOf[U](t, s.client.Context(), column, test.Persona).AuthIdentifier()
			}
			answer, err := (&DevMCP{t: t, client: s.client}).Call(test.Tool, arguments)
			want, what, actual := test.Answer, "answer", any(nil)
			switch {
			case err != nil && test.Error == nil:
				t.Fatalf("the tool refuses: %v", err)
			case err == nil && test.Error != nil:
				t.Fatalf("the tool answers %s, not an error", answer)
			case err != nil:
				want, what, actual = test.Error, "error", err.Error()
			default:
				if actual, err = decode(answer); err != nil {
					t.Fatal(err)
				}
			}
			wanted, err := decode(want)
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
	for _, accepted := range []*accepted{test.Rust, test.Go} {
		if accepted != nil && strings.TrimSpace(accepted.Note) == "" {
			return test, errors.New("it accepts a difference without a note")
		}
	}
	if test.Go == nil {
		return test, nil
	}
	whole, err := decode(sent)
	if err != nil {
		return test, err
	}
	for _, at := range slices.Sorted(maps.Keys(test.Go.Replace)) {
		with, err := decode(test.Go.Replace[at])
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
