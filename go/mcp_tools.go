package halogen

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"io"
	"maps"
	"reflect"
	"slices"
	"sync"
	"unicode/utf8"

	"github.com/google/jsonschema-go/jsonschema"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/mcpwire"
	"halogenhq.dev/halogen/schema"
)

// The tools' names on the wire.
const (
	describeResources = "describe-resources"
	listRecords       = "list-records"
	getRecord         = "get-record"
	searchRecords     = "search-records"
	createRecord      = "create-record"
	updateRecord      = "update-record"
	deleteRecord      = "delete-record"
	runAction         = "run-action"
)

// mcpTool is a tool as every panel lists it, before a resource or a credential narrows it.
type mcpTool struct {
	name, title, description string
	// What the tool asks of a resource. A run asks for the action that it names.
	kind bind.OperationKind
	// Twice the same call changes nothing more.
	idempotent bool
	schemas    func() (toolSchemas, error)
}

// The tools, in the order that a listing has them.
var mcpTools = []mcpTool{
	{
		name: describeResources, title: "Describe resources", kind: bind.OperationDescribe,
		description: "Describes the admin panel's resources that you may reach, or the one you name: what each holds, its fields with the JSON Schema of their values and their options, the filters, sorts and search of its list, the JSON Schemas of what create-record and update-record take, its actions, and the tools that apply to it. Call it before you list, read or write a resource's records.",
		schemas:     schemasOf[describeArguments](nil, reflect.TypeFor[describeOutput]()),
	},
	{
		name: listRecords, title: "List records", kind: bind.OperationList,
		description: "Lists a page of a resource's records, as its list in the admin panel does: in one of its tabs or lenses, searched, filtered, sorted and grouped by what describe-resources says the list offers, each with its key, its title and its attributes, and with `summaries`, its columns' summaries of the page and of every record that matches. Long texts come cut, with their length: get-record with `field` reads one whole. Pass `next` back as `cursor`, alone, for the next page.",
		schemas: schemasOf[listArguments](func(takes map[string]*jsonschema.Schema) {
			takes["search"].MaxLength = new(longestSearch)
			takes["per_page"].Minimum, takes["per_page"].Maximum = new(1.0), new(float64(maxExposedPage))
		}, reflect.TypeFor[listOutput]()),
	},
	{
		name: getRecord, title: "Get a record", kind: bind.OperationRead,
		description: "Reads one record of a resource as the admin panel's View page shows it, with its `version`, which update-record takes, and the related records that get-record reads in turn. Long texts come cut, with their length: name one attribute in `field` to read it whole.",
		schemas:     schemasOf[getArguments](nil, reflect.TypeFor[fieldOutput](), reflect.TypeFor[recordOutput]()),
	},
	{
		name: searchRecords, title: "Search records", kind: bind.OperationSearch,
		description: "Searches the records of every resource that you may search, as the admin panel's global search does, and gives each record found with its resource and key, which get-record reads.",
		schemas: schemasOf[searchArguments](func(takes map[string]*jsonschema.Schema) {
			takes["query"].MinLength, takes["query"].MaxLength = new(1), new(longestSearch)
		}, reflect.TypeFor[searchOutput]()),
	},
	{
		name: createRecord, title: "Create a record", kind: bind.OperationCreate,
		description: "Creates a record of a resource from `values`, by field name, as the JSON Schema of the resource's `create` in describe-resources describes them. Invalid values answer each field's error, and nothing is written.",
		schemas:     schemasOf[createArguments](nil, reflect.TypeFor[savedOutput]()),
	},
	{
		name: updateRecord, title: "Update a record", kind: bind.OperationUpdate, idempotent: true,
		description: "Saves the fields in `values` of a record, and leaves its others as they are, as the JSON Schema of the resource's `update` in describe-resources describes them. `version` is the one get-record gave: when someone saved the record since, nothing is written, and the error holds the record's current values and version to read before you try again. Invalid values answer each field's error.",
		schemas:     schemasOf[updateArguments](nil, reflect.TypeFor[savedOutput]()),
	},
	{
		name: deleteRecord, title: "Delete a record", kind: bind.OperationDelete, idempotent: true,
		description: "Deletes a record of a resource, as the admin panel's delete action does, once the user confirms it.",
		schemas:     schemasOf[deleteArguments](nil, reflect.TypeFor[deletedOutput]()),
	},
	{
		name: runAction, title: "Run an action", kind: bind.OperationAction,
		description: "Runs an action of a resource, as describe-resources lists it with the JSON Schema of its `input`: one that runs on a record takes its key in `keys`, a bulk action takes the keys of its records in `keys` or a `selection`, and one of the resource as a whole takes none. Without `resource`, it runs an action of the admin panel that describe-resources lists in `panelActions`. An action that requires versions takes the `version` that get-record gave, or the `versions` of a selection by key. An action that can't be undone asks the user to confirm it first. The result holds the action's outcome on each record and its data.",
		schemas: schemasOf[runArguments](func(takes map[string]*jsonschema.Schema) {
			takes["selection"].Properties["search"].MaxLength = new(longestSearch)
		}, reflect.TypeFor[queuedOutput](), reflect.TypeFor[ranOutput]()),
	},
}

// The longest words that a client searches with, as the panel's own search takes.
const longestSearch = 1000

func (t mcpTool) writes() bool {
	return !slices.Contains([]bind.OperationKind{bind.OperationDescribe, bind.OperationList, bind.OperationRead, bind.OperationSearch}, t.kind)
}

// toolSchemas are the JSON Schemas of a tool's arguments and of what it answers.
type toolSchemas struct {
	input, output map[string]any
	arguments     *jsonschema.Resolved
}

// schemasOf infers a tool's schemas once, as the first client asks, so that a panel without an MCP server spends
// nothing on them. One output schema covers what a tool answers and its errors.
func schemasOf[A any](adjust func(takes map[string]*jsonschema.Schema), answers ...reflect.Type) func() (toolSchemas, error) {
	return sync.OnceValues(func() (toolSchemas, error) {
		var schemas toolSchemas
		input, err := inferredSchema(reflect.TypeFor[A]())
		if err != nil {
			return schemas, err
		}
		if adjust != nil {
			adjust(input.Properties)
		}
		if schemas.arguments, err = input.Resolve(nil); err != nil {
			return schemas, err
		}
		if err := remarshal(input, &schemas.input); err != nil {
			return schemas, err
		}
		outputs := []any{}
		for _, answer := range answers {
			described, err := inferredSchema(answer)
			if err != nil {
				return schemas, err
			}
			outputs = append(outputs, described)
		}
		outputs = append(outputs, map[string]any{
			"type":       "object",
			"properties": map[string]any{"error": map[string]any{"type": "string"}, "message": map[string]any{"type": "string"}},
			"required":   []string{"error", "message"},
		})
		schemas.output = map[string]any{"type": "object", "anyOf": outputs}

		return schemas, nil
	})
}

func inferredSchema(t reflect.Type) (*jsonschema.Schema, error) {
	textOrInteger := &jsonschema.Schema{Types: []string{"string", "integer"}}
	object := &jsonschema.Schema{Type: "object"}
	own := map[reflect.Type]*jsonschema.Schema{
		reflect.TypeFor[recordKey]():              textOrInteger,
		reflect.TypeFor[schema.RecordVersion]():   textOrInteger,
		reflect.TypeFor[schema.RecordGroup]():     object,
		reflect.TypeFor[schema.TableSummaries]():  object,
		reflect.TypeFor[resourceDescription]():    object,
		reflect.TypeFor[panelActionDescription](): object,
	}
	known := map[reflect.Type]bool{}
	for t := range own {
		known[t] = true
	}
	writesOwnJSON(t, own, known)

	return jsonschema.ForType(t, &jsonschema.ForOptions{TypeSchemas: own})
}

// definition is the tool as a client reaches it: with the slugs of the resources that it applies to.
func (t mcpTool) definition(slugs []any, destructive bool) (mcpwire.Tool, error) {
	schemas, err := t.schemas()
	if err != nil {
		return mcpwire.Tool{}, err
	}
	input := maps.Clone(schemas.input)
	if properties, ok := input["properties"].(map[string]any); ok && properties["resource"] != nil {
		properties = maps.Clone(properties)
		input["properties"] = properties
		if resource, ok := properties["resource"].(map[string]any); ok && len(slugs) > 0 {
			resource = maps.Clone(resource)
			resource["enum"] = slugs
			if nullable(resource) {
				resource["enum"] = append(slices.Clone(slugs), nil)
			}
			properties["resource"] = resource
		} else {
			delete(properties, "resource")
		}
	}

	return mcpwire.Tool{
		Name: t.name, Title: t.title, Description: t.description, Input: input, Output: schemas.output,
		ReadOnly: !t.writes(), Destructive: t.name == deleteRecord || t.name == runAction && destructive, Idempotent: t.idempotent,
	}, nil
}

// read checks the arguments of a call against the tool's JSON Schema, then reads them into the tool's own type.
func (t mcpTool) read(arguments jsontext.Value, into any) error {
	schemas, err := t.schemas()
	if err != nil {
		return err
	}
	if len(arguments) == 0 || arguments.Kind() == 'n' {
		arguments = jsontext.Value("{}")
	}
	var sent map[string]any
	if arguments.Kind() != '{' || json.Unmarshal(arguments, &sent) != nil {
		return invalidArguments("Send them as a JSON object.")
	}
	if err := schemas.arguments.Validate(sent); err != nil {
		return invalidArguments(err.Error())
	}
	if err := json.Unmarshal(arguments, into); err != nil {
		return invalidArguments(err.Error())
	}

	return nil
}

func invalidArguments(problem string) error {
	return newToolError("invalid", "The arguments aren't valid: %s", problem)
}

func withArguments[A any](r *web.Request, tool mcpTool, call mcpwire.Call, run func(r *web.Request, arguments A, call mcpwire.Call) (mcpwire.Result, error)) (mcpwire.Result, error) {
	var arguments A
	if err := tool.read(call.Arguments, &arguments); err != nil {
		return mcpwire.Result{}, err
	}

	return run(r, arguments, call)
}

// recordKey is a record's key, or its version, as a client sends it: text or an integer.
type recordKey string

// UnmarshalJSONFrom keeps an integer's digits, whatever its size.
func (k *recordKey) UnmarshalJSONFrom(decoder *jsontext.Decoder) error {
	value, err := decoder.ReadValue()
	if err != nil {
		return err
	}
	key, ok := keyIn(value)
	if !ok {
		return errors.New("a key is text or an integer")
	}
	*k = recordKey(key)

	return nil
}

func keyTexts(keys []recordKey) []string {
	texts := make([]string, len(keys))
	for i, key := range keys {
		texts[i] = string(key)
	}

	return texts
}

// listed is the tools that the caller reaches, each with the resources that it applies to.
func (s *mcpServer) listed(r *web.Request) ([]mcpwire.Tool, error) {
	slugs := map[string][]any{}
	opened, err := s.panelActions(r)
	if err != nil {
		return nil, err
	}
	destructive := slices.ContainsFunc(opened, func(run panelRun) bool { return confirmsRun(run.action) })
	for _, res := range s.reachable(r) {
		reach, err := s.reach(r, res)
		if err != nil {
			return nil, err
		}
		destructive = destructive || slices.ContainsFunc(reach.actions, func(reached reachedAction) bool { return confirmsRun(reached.action) })
		for _, tool := range reach.tools {
			if !slices.Contains(slugs[tool], any(res.labels.Slug)) {
				slugs[tool] = append(slugs[tool], res.labels.Slug)
			}
		}
	}
	listed := []mcpwire.Tool{}
	for _, tool := range mcpTools {
		if len(slugs[tool.name]) == 0 && (tool.name != runAction || len(opened) == 0) {
			continue
		}
		definition, err := tool.definition(slugs[tool.name], destructive)
		if err != nil {
			return nil, err
		}
		listed = append(listed, definition)
	}

	return listed, nil
}

// toolReach is what the caller reaches of a resource: the tools that apply to it, and its actions.
type toolReach struct {
	tools   []string
	actions []reachedAction
}

func (s *mcpServer) reach(r *web.Request, res *resource) (toolReach, error) {
	var reached toolReach
	var err error
	if reached.actions, err = s.actionsOf(r, res); err != nil {
		return toolReach{}, err
	}
	for _, tool := range mcpTools {
		applies := len(reached.actions) > 0
		if tool.name == searchRecords && !s.isSearched(res) {
			continue
		}
		if tool.name != runAction {
			if applies, err = s.can(r, res, tool.kind, ""); err != nil {
				return toolReach{}, err
			}
		}
		if applies {
			reached.tools = append(reached.tools, tool.name)
		}
	}

	return reached, nil
}

// The longest text that an answer holds whole.
const longestText = 2000

// truncated cuts each text that is too long to answer whole, and says so beside its length. It keeps the numbers as
// they are written.
func truncated(value jsontext.Value) (jsontext.Value, error) {
	if len(value) <= longestText {
		return value, nil
	}
	decoder := jsontext.NewDecoder(bytes.NewReader(value))
	var answer bytes.Buffer
	encoder := jsontext.NewEncoder(&answer)
	for {
		within, length := decoder.StackIndex(decoder.StackDepth())
		token, err := decoder.ReadToken()
		if errors.Is(err, io.EOF) {
			return bytes.TrimSpace(answer.Bytes()), nil
		}
		if err != nil {
			return nil, err
		}
		isName := within == '{' && length%2 == 0
		if token.Kind() == '"' && !isName {
			text := token.String()
			if cut, ok := cutText(text); ok {
				if err := json.MarshalEncode(encoder, cut); err != nil {
					return nil, err
				}
				continue
			}
		}
		if err := encoder.WriteToken(token); err != nil {
			return nil, err
		}
	}
}

type shortened struct {
	Text      string `json:"text"`
	Truncated bool   `json:"truncated"`
	Length    int    `json:"length"`
}

func cutText(text string) (shortened, bool) {
	if len(text) <= longestText {
		return shortened{}, false
	}
	length := utf8.RuneCountInString(text)
	if length <= longestText {
		return shortened{}, false
	}
	runes := 0
	for at := range text {
		if runes == longestText {
			return shortened{Text: text[:at], Truncated: true, Length: length}, true
		}
		runes++
	}

	return shortened{}, false
}

func truncatedAll(attributes schema.ResourceRecord) (schema.ResourceRecord, error) {
	short := make(schema.ResourceRecord, len(attributes))
	for name, value := range attributes {
		cut, err := truncated(value)
		if err != nil {
			return nil, err
		}
		short[name] = cut
	}

	return short, nil
}
