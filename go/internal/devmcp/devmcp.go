// Package devmcp answers the tools of halogen:mcp, Halogen's development
// server for coding agents, without the protocol, which package stdio
// speaks. It reads the docs of this version and the panels of the
// application, and never a record.
package devmcp

import (
	"bytes"
	"context"
	"embed"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"slices"
	"strings"
	"sync"

	laravel "go.laravel.com"
	"go.laravel.com/config"

	"halogenhq.dev/halogen/internal/development"
	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/redaction"
)

// server.json is the repository's conformance/dev-mcp/server.json, and docs.json the docs of this version, which CI
// writes with scripts/docs.mjs.
//
//go:embed resources
var resources embed.FS

// Definition is what the server says of itself and its tools, the same in
// each implementation.
type Definition struct {
	Instructions string `json:"instructions"`
	// Closed takes the instructions' place where the server answers nothing.
	Closed string `json:"closed"`
	Tools  []Tool `json:"tools"`
}

// Tool is a tool as the protocol lists it.
type Tool struct {
	Name         string         `json:"name"`
	Title        string         `json:"title"`
	Description  string         `json:"description"`
	InputSchema  jsontext.Value `json:"inputSchema"`
	OutputSchema jsontext.Value `json:"outputSchema"`
	Annotations  Annotations    `json:"annotations"`
}

// Annotations are what a client may assume of a tool.
type Annotations struct {
	ReadOnly    bool `json:"readOnlyHint"`
	Destructive bool `json:"destructiveHint"`
	Idempotent  bool `json:"idempotentHint"`
	OpenWorld   bool `json:"openWorldHint"`
}

// Every argument is a string.
type inputSchema struct {
	Properties map[string]struct {
		Enum []string `json:"enum"`
	} `json:"properties"`
	Required []string `json:"required"`
}

// Define returns the server's definition.
var Define = sync.OnceValue(func() Definition {
	var definition Definition
	if err := decode("server.json", &definition); err != nil {
		panic(fmt.Errorf("halogen: the development server's definition: %w", err))
	}

	return definition
})

func decode(name string, into any) error {
	data, err := fs.ReadFile(resources, "resources/"+name)
	if err != nil {
		return err
	}

	return json.Unmarshal(data, into)
}

// IsOpen reports whether the server answers in the environment of ctx: on a
// developer's machine and in tests.
func IsOpen(ctx context.Context) bool {
	env := config.From(ctx).App.Env

	return env == config.Local || env == config.Testing
}

// Find returns the tool whose name is name.
func Find(name string) (Tool, bool) {
	tools := Define().Tools
	at := slices.IndexFunc(tools, func(tool Tool) bool { return tool.Name == name })
	if at < 0 {
		return Tool{}, false
	}

	return tools[at], true
}

// Call returns what the tool answers to arguments, an object, over the
// application of ctx. Its error is a [development.Refusal], which tells the
// agent what is wrong with the call.
func (t Tool) Call(ctx context.Context, arguments jsontext.Value) (jsontext.Value, error) {
	if !IsOpen(ctx) {
		return nil, development.Refusal(Define().Closed)
	}
	answer, err := t.answer(ctx, arguments)
	if err == nil {
		return answer, nil
	}
	if refusal, ok := errors.AsType[development.Refusal](err); ok {
		return nil, refusal
	}
	laravel.Report(ctx, fmt.Errorf("halogen:mcp's %s tool: %w", t.Name, err))

	return nil, development.Refusal("The tool failed. The application's log has the error.")
}

func (t Tool) answer(ctx context.Context, sent jsontext.Value) (jsontext.Value, error) {
	arguments, err := t.arguments(sent)
	if err != nil {
		return nil, err
	}
	switch t.Name {
	case "search-docs":
		docs, err := docs()
		if err != nil {
			return nil, err
		}
		return encode(docs.search(arguments["query"], arguments["page"]))
	case "read-doc":
		docs, err := docs()
		if err != nil {
			return nil, err
		}
		return encode(docs.read(arguments["page"], arguments["heading"]))
	case "list-resources":
		listed := struct {
			Panels []development.Summary `json:"panels"`
		}{}
		for _, panel := range development.Panels(ctx) {
			listed.Panels = append(listed.Panels, panel.Summary(ctx))
		}
		return encode(listed, nil)
	case "describe-resource":
		panel, err := panelOf(ctx, arguments["panel"])
		if err != nil {
			return nil, err
		}
		described, err := panel.Describe(ctx, arguments["resource"])
		if err != nil {
			return nil, err
		}
		return schemaAnswer(ctx, described, nil)
	case "page-schema":
		panel, err := panelOf(ctx, arguments["panel"])
		if err != nil {
			return nil, err
		}
		shown, err := panel.PageSchema(ctx, arguments["resource"], arguments["page"], arguments["as"])
		if err != nil {
			return nil, err
		}
		return schemaAnswer(ctx, shown, shown.DefaultFuncColumns)
	case "doctor":
		var reports doctor.Reports
		for _, panel := range development.Panels(ctx) {
			report, err := panel.Checkup(ctx)
			if err != nil {
				return nil, err
			}
			reports.Add(panel.ID, report)
		}
		return encode(reports, nil)
	}

	return nil, fmt.Errorf("the tool %s has a definition and no answer", t.Name)
}

func encode(answer any, err error) (jsontext.Value, error) {
	if err != nil {
		return nil, err
	}

	return json.Marshal(answer)
}

// A schema may hold what a host's closures read: a secret, a user's own default or the application's URL.
func schemaAnswer(ctx context.Context, answer any, defaultFuncColumns []string) (jsontext.Value, error) {
	encoded, err := json.Marshal(answer)
	if err != nil {
		return nil, err
	}
	var members map[string]jsontext.Value
	if err := json.Unmarshal(encoded, &members); err != nil {
		return nil, err
	}
	var resource map[string]jsontext.Value
	if err := json.Unmarshal(members["schema"], &resource); err != nil {
		return nil, err
	}
	if resource["form"], err = redaction.Defaults(resource["form"], defaultFuncColumns); err != nil {
		return nil, err
	}
	if members["schema"], err = json.Marshal(resource); err != nil {
		return nil, err
	}
	if encoded, err = json.Marshal(members); err != nil {
		return nil, err
	}
	encoded, err = withoutIconNodes(encoded)
	if err != nil {
		return nil, err
	}
	redacted, err := redaction.Redact(encoded, config.From(ctx).App.URL)

	return bytes.TrimSpace(redacted), err
}

// The drawings of the icons, which the schema names, tell an agent nothing.
func withoutIconNodes(value jsontext.Value) (jsontext.Value, error) {
	switch value.Kind() {
	case '{':
		var object map[string]jsontext.Value
		if err := json.Unmarshal(value, &object); err != nil {
			return nil, err
		}
		delete(object, "iconNodes")
		for key, member := range object {
			kept, err := withoutIconNodes(member)
			if err != nil {
				return nil, err
			}
			object[key] = kept
		}
		return json.Marshal(object)
	case '[':
		var items []jsontext.Value
		if err := json.Unmarshal(value, &items); err != nil {
			return nil, err
		}
		for i, item := range items {
			kept, err := withoutIconNodes(item)
			if err != nil {
				return nil, err
			}
			items[i] = kept
		}
		return json.Marshal(items)
	}

	return value, nil
}

// The SDK hands over a raw tool's arguments as the client sent them.
func (t Tool) arguments(sent jsontext.Value) (map[string]string, error) {
	var schema inputSchema
	if err := json.Unmarshal(t.InputSchema, &schema); err != nil {
		return nil, err
	}
	var values map[string]jsontext.Value
	if len(sent) > 0 {
		if err := json.Unmarshal(sent, &values); err != nil {
			return nil, development.Refusal("The arguments must be an object.")
		}
	}
	names := slices.Sorted(maps.Keys(values))
	for _, name := range names {
		if _, ok := schema.Properties[name]; !ok {
			return nil, development.Refusal(fmt.Sprintf("Unknown argument `%s`.", name))
		}
	}
	for _, name := range schema.Required {
		if _, ok := values[name]; !ok {
			return nil, development.Refusal(fmt.Sprintf("`%s` is required.", name))
		}
	}
	arguments := map[string]string{}
	for _, name := range names {
		var value string
		if err := json.Unmarshal(values[name], &value); err != nil || values[name].Kind() != '"' {
			return nil, development.Refusal(fmt.Sprintf("`%s` must be a string.", name))
		}
		if allowed := schema.Properties[name].Enum; allowed != nil && !slices.Contains(allowed, value) {
			return nil, development.Refusal(fmt.Sprintf("`%s` must be one of: %s.", name, strings.Join(allowed, ", ")))
		}
		arguments[name] = value
	}

	return arguments, nil
}

func panelOf(ctx context.Context, id string) (development.Panel, error) {
	var ids []string
	for _, panel := range development.Panels(ctx) {
		if panel.ID == id {
			return panel, nil
		}
		ids = append(ids, panel.ID)
	}

	return development.Panel{}, development.Refusal(fmt.Sprintf("The application has no panel `%s`. Its panels: %s.", id, strings.Join(ids, ", ")))
}
