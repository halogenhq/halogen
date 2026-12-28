package halogentest

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"testing"

	"github.com/santhosh-tekuri/jsonschema/v6"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/devmcp"
)

// DevMCP is an application's development server, halogen:mcp, as a test calls it, without its
// transport or its build tag, which only search-docs and read-doc need. Each answer is checked
// against what its tool says of it and against the contract.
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
