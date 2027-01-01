package halogen

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"maps"
	"reflect"
	"slices"
	"strings"
	"sync"
	"unicode/utf8"

	"github.com/google/jsonschema-go/jsonschema"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// toolbox is the panel's tools for AI, each a door into the panel's own reads, writes and actions for the user that its
// caller acts as, whoever calls it. A closed resource and a record outside the user's scope are "not found" alike, so
// that neither is revealed.
type toolbox struct {
	panel  *panel
	caller *caller
	// The actions of the panel and of its pages that the caller opens.
	actions []bind.ActionRef
	// asksEveryWrite asks the user before every action, as the assistant does, where an MCP client asks its own user
	// before a call and the panel asks only before an action that confirms.
	asksEveryWrite bool
}

// approval reports whether the user said yes to a call. A tool asks past the resource's gates, so that a call that they
// refuse doesn't use the yes up.
type approval func(r *web.Request) (bool, error)

// toolReply is what a tool gives its caller: an answer as JSON, with what it is about in words, or a proposal.
type toolReply struct {
	about string
	value jsontext.Value
	// queued is a run that goes on in the queue. The answer is for a caller that can't follow it.
	queued *ranAction
	// proposal is a call that waits for the user's yes. It is checked, and nothing ran.
	proposal *proposal
	// notification is the toast of a run with its Undo, which the assistant's step shows.
	notification *offeredToast
}

// proposal is what the user is asked to approve: the question, the URL of the panel's own modal for it, or "", and
// the write's label with the keys of the records that it writes, whether it destroys them and whether what it writes can
// be put back, by its step's Undo or from the trash.
type proposal struct {
	message, page, label string
	keys                 []string
	// shown are the route keys of keys, where a link's keys are the model's.
	shown                 []string
	destructive, undoable bool
	// version is the record's that the write takes, which an approval checks.
	version string
	input   []schema.ProposalInput
	// resource is the slug of the resource whose records keys names, where it isn't the call's, as a relation's.
	resource string
	// place says whose relation the records are linked to or unlinked from, after their names.
	place string
}

// answered is the reply of a tool that did what it was asked.
func answered(about string, value any) (toolReply, error) {
	encoded, err := json.Marshal(value, json.Deterministic(true))

	return toolReply{about: about, value: encoded}, err
}

func (b *toolbox) call(r *web.Request, tool aiTool, arguments jsontext.Value, approved approval) (toolReply, error) {
	reply, err := b.answer(r, tool, arguments, approved)
	if err != nil {
		err = b.advised(r, tool, arguments, err)
	}
	if reply.proposal != nil {
		b.tell(r, tool.name, arguments, AIToolOutcomeProposed, len(reply.proposal.keys))
	} else {
		b.tell(r, tool.name, arguments, outcomeOf(r, err), recordsIn(reply.value))
	}

	return reply, err
}

// tell tells the application's listeners of a call, and never what it sent or read.
func (b *toolbox) tell(r *web.Request, tool string, arguments jsontext.Value, outcome AIToolOutcome, records int) {
	dispatch(r, AIToolCalled{
		Panel: b.panel.path, Actor: b.caller.user.AuthIdentifier(), Origin: OriginOf(r), Tenant: tenantKeyOf(r),
		Tool: tool, Resource: b.panel.resourceNamed(arguments), Records: records, Outcome: outcome,
	})
}

func outcomeOf(r *web.Request, err error) AIToolOutcome {
	if err == nil {
		return AIToolOutcomeAnswered
	}
	_, lacksScope := errors.AsType[*missingScope](err)
	if _, refused := toolErrorOf(r, err); refused || lacksScope {
		return AIToolOutcomeRefused
	}

	return AIToolOutcomeFailed
}

// resourceNamed is the slug of the resource that a call names, or "" for none that the panel has.
func (p *panel) resourceNamed(arguments jsontext.Value) string {
	var asked struct {
		Resource string `json:"resource"`
	}
	if json.Unmarshal(arguments, &asked) != nil || p.resourceBySlug(asked.Resource) == nil {
		return ""
	}

	return asked.Resource
}

// recordsIn is how many records an answer holds: those that it lists, or the one that it is of.
func recordsIn(answer jsontext.Value) int {
	var held struct {
		Parts    []jsontext.Value `json:"parts"`
		Records  jsontext.Value   `json:"records"`
		Results  []jsontext.Value `json:"results"`
		Outcomes []jsontext.Value `json:"outcomes"`
		Record   jsontext.Value   `json:"record"`
		Key      jsontext.Value   `json:"key"`
	}
	if json.Unmarshal(answer, &held) != nil {
		return 0
	}
	count := len(held.Results) + len(held.Outcomes)
	for _, part := range held.Parts {
		count += recordsIn(part)
	}
	switch held.Records.Kind() {
	case '[':
		var listed []jsontext.Value
		_ = json.Unmarshal(held.Records, &listed)
		count += len(listed)
	// A queued run answers how many it goes over.
	case '0':
		var queued int
		_ = json.Unmarshal(held.Records, &queued)
		count += queued
	}
	if held.Key != nil || held.Record != nil {
		count++
	}

	return count
}

// advised is err with what the model corrects the call by, from the tools that the caller is offered alone.
func (b *toolbox) advised(r *web.Request, tool aiTool, arguments jsontext.Value, err error) error {
	var asked struct {
		Resource *string `json:"resource"`
	}
	if json.Unmarshal(arguments, &asked) != nil || asked.Resource == nil {
		return err
	}
	if _, ok := errors.AsType[*missingScope](err); ok {
		return err
	}
	refused, ok := toolErrorOf(r, err)
	if !ok || refused.code != "not_found" && refused.code != "invalid" {
		return err
	}
	slug := *asked.Resource
	offered := map[string][]string{}
	for _, res := range b.panel.reachable(r) {
		reach, failed := b.reach(r, res)
		if failed != nil {
			return failed
		}
		for _, name := range reach.tools {
			if !slices.Contains(offered[name], res.labels.Slug) {
				offered[name] = append(offered[name], res.labels.Slug)
			}
		}
	}
	takes := func(name string) bool { return slices.Contains(offered[name], slug) }
	_, own := errors.AsType[*toolError](err)
	switch {
	case refused.code == "not_found" && !takes(tool.name):
		if len(offered[tool.name]) == 0 {
			return err
		}
		return refused.saying(" " + tool.name + " takes `" + strings.Join(offered[tool.name], "`, `") + "`.")
	case refused.code == "not_found" && !own:
		var finds []string
		if takes(searchRecords) {
			finds = append(finds, "search-records finds a record by its words")
		}
		if takes(listRecords) {
			finds = append(finds, "list-records lists those of `"+slug+"`")
		}
		if len(finds) > 0 {
			return refused.saying(" " + strings.Join(finds, ", and ") + ".")
		}
	case refused.code == "invalid" && refused.namesValue() && takes(describeResources):
		return refused.saying(" describe-resources says what `" + slug + "` takes.")
	}

	return err
}

func (b *toolbox) answer(r *web.Request, tool aiTool, arguments jsontext.Value, approved approval) (toolReply, error) {
	switch tool.name {
	case describeResources:
		return withArguments(r, tool, arguments, b.describeResources)
	case listRecords:
		return withArguments(r, tool, arguments, b.listRecords)
	case getRecord:
		return withArguments(r, tool, arguments, b.getRecord)
	case searchRecords:
		return withArguments(r, tool, arguments, b.searchRecords)
	case createRecord:
		return withArguments(r, tool, arguments, b.createRecord)
	case updateRecord:
		return withArguments(r, tool, arguments, b.updateRecord)
	case deleteRecord:
		return withArguments(r, tool, arguments, func(r *web.Request, asked deleteArguments) (toolReply, error) {
			return b.deleteRecord(r, asked, approved)
		})
	case runAction:
		return withArguments(r, tool, arguments, func(r *web.Request, asked runArguments) (toolReply, error) {
			return b.runAction(r, asked, approved)
		})
	}

	return toolReply{}, fmt.Errorf("halogen: the panel lists the tool %s, which nothing runs", tool.name)
}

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

// aiTool is a tool as every panel lists it, before a resource or a credential narrows it.
type aiTool struct {
	name, title, description string
	// What the tool asks of a resource. A run asks for the action that it names.
	kind bind.OperationKind
	// Twice the same call changes nothing more.
	idempotent bool
	schemas    func() (toolSchemas, error)
}

// The tools, in the order that a listing has them.
var aiTools = []aiTool{
	{
		name: describeResources, title: "Describe resources", kind: bind.OperationDescribe,
		description: "Describes the resources that you may reach, or the one you name: its fields, its list's tabs, lenses, filters, sorts and groups, what a create and an update take, its actions and relationships, and the tools that apply to it, with JSON Schemas. Call it before you filter or sort a list, write a record or run an action.",
		schemas:     schemasOf[describeArguments](nil, reflect.TypeFor[describeOutput]()),
	},
	{
		name: listRecords, title: "List records", kind: bind.OperationList,
		description: "Lists a page of a resource's records, as its list in the admin panel does, each with its key, title, `url` and attributes. To count the records that match, ask for one with `per_page` 1 and read `count`. A long text comes cut, with its length.",
		schemas: schemasOf[listArguments](func(takes map[string]*jsonschema.Schema) {
			takes["search"].MaxLength = new(longestSearch)
			takes["per_page"].Minimum, takes["per_page"].Maximum = new(1.0), new(float64(maxExposedPage))
		}, reflect.TypeFor[listOutput]()),
	},
	{
		name: getRecord, title: "Get a record", kind: bind.OperationRead,
		description: "Reads one record as its View page shows it, with its `url`, its `version`, which a write sends back, and its related records. A long text comes cut, with its length: name the attribute in `field` to read it whole.",
		schemas:     schemasOf[getArguments](nil, reflect.TypeFor[fieldOutput](), reflect.TypeFor[recordOutput]()),
	},
	{
		name: searchRecords, title: "Search records", kind: bind.OperationSearch,
		description: "Searches every resource that you may search for records by their words, and gives the resource, key, title and `url` of each.",
		schemas: schemasOf[searchArguments](func(takes map[string]*jsonschema.Schema) {
			takes["query"].MinLength, takes["query"].MaxLength = new(1), new(longestSearch)
		}, reflect.TypeFor[searchOutput]()),
	},
	{
		name: createRecord, title: "Create a record", kind: bind.OperationCreate,
		description: "Creates a record from `values`, as the resource's `create` schema describes them. An invalid value is refused with its field's error, and nothing is written.",
		schemas:     schemasOf[createArguments](nil, reflect.TypeFor[savedOutput]()),
	},
	{
		name: updateRecord, title: "Update a record", kind: bind.OperationUpdate, idempotent: true,
		description: "Saves the fields in `values` of a record, as the resource's `update` schema describes them, and leaves its others as they are. When someone saved the record since `version`, nothing is written, and the error holds its current values and version. An invalid value is refused with its field's error.",
		schemas:     schemasOf[updateArguments](nil, reflect.TypeFor[savedOutput]()),
	},
	{
		name: deleteRecord, title: "Delete a record", kind: bind.OperationDelete, idempotent: true,
		description: "Deletes a record, once the user confirms it.",
		schemas:     schemasOf[deleteArguments](nil, reflect.TypeFor[deletedOutput]()),
	},
	{
		name: runAction, title: "Run an action", kind: bind.OperationAction,
		description: "Runs an action of a resource: one on a record takes its key in `keys`, a bulk action takes `keys` or a `selection`, and one of the resource as a whole takes neither. Without `resource`, it runs one of the admin panel's own `panelActions`. With `relationship` and `record`, it links the related records in `keys` to the record or unlinks them. An action that requires versions takes `version`, or `versions` by key for a bulk action. The user confirms an unlink and what can't be undone first. The answer gives the outcome on each record.",
		schemas: schemasOf[runArguments](func(takes map[string]*jsonschema.Schema) {
			takes["selection"].Properties["search"].MaxLength = new(longestSearch)
		}, reflect.TypeFor[queuedOutput](), reflect.TypeFor[ranOutput]()),
	},
}

// The longest words that a client searches with, as the panel's own search takes.
const longestSearch = 1000

func (t aiTool) writes() bool {
	return !slices.Contains([]bind.OperationKind{bind.OperationDescribe, bind.OperationList, bind.OperationRead, bind.OperationSearch}, t.kind)
}

// toolSchemas are the JSON Schemas of a tool's arguments and of what it answers.
type toolSchemas struct {
	input, output map[string]any
	arguments     *jsonschema.Resolved
}

// schemasOf infers a tool's schemas once, as the first client asks, so that a panel without AI spends nothing on
// them. One output schema covers what a tool answers and its errors.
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
		reflect.TypeFor[schema.StoredVersion]():   textOrInteger,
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

// toolDefinition is a tool as a model reads it, with the JSON Schemas of what it takes and answers.
type toolDefinition struct {
	Name, Title, Description string
	Input, Output            map[string]any
	// ReadOnly, Destructive and Idempotent are hints, by which nobody is authorized.
	ReadOnly, Destructive, Idempotent bool
	// Document is the address of the document that draws what the tool answers, or "".
	Document string
}

// definition is the tool as a caller reaches it: with the slugs of the resources that it applies to.
func (t aiTool) definition(slugs []any, destructive bool) (toolDefinition, error) {
	schemas, err := t.schemas()
	if err != nil {
		return toolDefinition{}, err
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

	return toolDefinition{
		Name: t.name, Title: t.title, Description: t.description, Input: input, Output: schemas.output,
		ReadOnly: !t.writes(), Destructive: t.name == deleteRecord || t.name == runAction && destructive, Idempotent: t.idempotent,
	}, nil
}

// read checks the arguments of a call against the tool's JSON Schema, then reads them into the tool's own type.
func (t aiTool) read(arguments jsontext.Value, into any) error {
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

func withArguments[A any](r *web.Request, tool aiTool, sent jsontext.Value, run func(r *web.Request, arguments A) (toolReply, error)) (toolReply, error) {
	var arguments A
	if err := tool.read(sent, &arguments); err != nil {
		return toolReply{}, err
	}

	return run(r, arguments)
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

// definitions are the tools that the caller reaches, each with the resources that it applies to.
func (b *toolbox) definitions(r *web.Request) ([]toolDefinition, error) {
	slugs := map[string][]any{}
	opened, err := b.panelActions(r)
	if err != nil {
		return nil, err
	}
	destructive := slices.ContainsFunc(opened, func(run panelRun) bool { return confirmsRun(run.action) })
	for _, res := range b.panel.reachable(r) {
		reach, err := b.reach(r, res)
		if err != nil {
			return nil, err
		}
		destructive = destructive || slices.ContainsFunc(reach.actions, func(reached reachedAction) bool { return confirmsRun(reached.action) }) ||
			slices.ContainsFunc(reach.relations, reachedRelation.unlinks)
		for _, tool := range reach.tools {
			if !slices.Contains(slugs[tool], any(res.labels.Slug)) {
				slugs[tool] = append(slugs[tool], res.labels.Slug)
			}
		}
	}
	listed := []toolDefinition{}
	for _, tool := range aiTools {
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

func (b *toolbox) can(r *web.Request, res *resource, kind bind.OperationKind, action string) (bool, error) {
	decided, err := can(r, b.caller, res, through(bind.InterfaceAI, kind, action), nil)

	return decided.kind == allowed, err
}

// One answer for a resource that doesn't exist and for one that is closed to AI clients, so that neither is revealed.
func unknownResource(slug string) *toolError {
	return newToolError("not_found", "No resource `%s` is open to you: describe-resources lists those that are.", slug)
}

// decidedOn is the refusal of a verdict, or nil.
func decidedOn(decided verdict, slug string) error {
	switch decided.kind {
	case closed:
		return unknownResource(slug)
	case insufficientScope:
		return &missingScope{decided.scope}
	case denied:
		return decided.denial
	}

	return nil
}

// target is the resource of a call, under its parent's record for a nested one, which is refused without it rather than
// read as every parent's.
func (b *toolbox) target(r *web.Request, slug string, parent *recordKey, kind bind.OperationKind, action string) (exposed, error) {
	resources := b.panel.reachable(r)
	index := slices.IndexFunc(resources, func(resource *resource) bool { return resource.labels.Slug == slug })
	if index < 0 {
		return exposed{}, unknownResource(slug)
	}
	res := resources[index]
	operation := through(bind.InterfaceAI, kind, action)
	if !res.exposure(b.panel, bind.InterfaceAI).Allows(operation.Operation) {
		return exposed{}, unknownResource(slug)
	}
	owner := res.parent()
	switch {
	case owner == nil && parent != nil:
		return exposed{}, newToolError("invalid", "`%s` isn't nested under another resource's records: send no `parent`.", slug)
	case owner != nil && parent == nil:
		return exposed{}, newToolError("invalid", "`%s` holds the records of one `%s` record at a time: name its key in `parent`.", slug, owner.labels.Slug)
	case owner != nil:
		bound, err := res.nestUnder(r, b.panel.base(r), string(*parent))
		if err != nil {
			return exposed{}, err
		}
		res = bound
	}
	decided, err := can(r, b.caller, res, operation, nil)
	if err == nil {
		err = decidedOn(decided, slug)
	}

	return exposed{panel: b.panel, resource: res, at: bind.InterfaceAI, caller: b.caller}, err
}

// toolReach is what the caller reaches of a resource: the tools that apply to it, its actions and the relations whose
// records it links and unlinks.
type toolReach struct {
	tools     []string
	actions   []reachedAction
	relations []reachedRelation
}

func (b *toolbox) reach(r *web.Request, res *resource) (toolReach, error) {
	var reached toolReach
	var err error
	if reached.actions, err = b.actionsOf(r, res); err != nil {
		return toolReach{}, err
	}
	if reached.relations, err = b.relationsOf(r, res); err != nil {
		return toolReach{}, err
	}
	for _, tool := range aiTools {
		applies := len(reached.actions)+len(reached.relations) > 0
		if tool.name == searchRecords && !b.isSearched(res) {
			continue
		}
		if tool.name != runAction {
			if applies, err = b.can(r, res, tool.kind, ""); err != nil {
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

	return withTexts(value, func(text string) (any, bool) {
		cut, ok := cutText(text)
		return cut, ok
	})
}

// withTexts is value with each of its texts, the names of an object's members aside, as change has it.
func withTexts(value jsontext.Value, change func(text string) (any, bool)) (jsontext.Value, error) {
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
			if changed, ok := change(token.String()); ok {
				if err := json.MarshalEncode(encoder, changed); err != nil {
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
