package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/url"
	"slices"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/assistantstream"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// The assistant's own tools, beside the toolbox's.
const (
	getSharedContext = "get-shared-context"
	suggestEdits     = "suggest-edits"
)

// openedContext is what of a message's context the assistant may read, which is all that it hears of: a page, a
// selection or a form of a resource that isn't open to AI shares nothing.
func (p *panel) openedContext(context []schema.SharedContext) []schema.SharedContext {
	opens := func(slug string, kinds ...bind.OperationKind) bool {
		index := slices.IndexFunc(p.resources, func(resource *resource) bool { return resource.labels.Slug == slug })

		return index >= 0 && slices.ContainsFunc(kinds, func(kind bind.OperationKind) bool {
			return p.resources[index].exposure(p, bind.InterfaceAI).Allows(bind.Operation{Kind: kind})
		})
	}

	return slices.DeleteFunc(context, func(shared schema.SharedContext) bool {
		switch {
		case shared.Record != nil:
			return !opens(shared.Record.Resource, bind.OperationRead)
		case shared.List != nil:
			return !opens(shared.List.Resource, bind.OperationList)
		case shared.Selection != nil:
			return !opens(shared.Selection.Resource, bind.OperationRead)
		case shared.Form != nil && shared.Form.Key != nil:
			return !opens(shared.Form.Resource, bind.OperationRead, bind.OperationUpdate)
		case shared.Form != nil:
			return !opens(shared.Form.Resource, bind.OperationRead, bind.OperationCreate)
		}

		return false
	})
}

// sharedLabels are how the conversation names what a message shares, as the user on r may read it.
func (p *panel) sharedLabels(r *web.Request, context []schema.SharedContext) ([]schema.SharedContextLabel, error) {
	var labels []schema.SharedContextLabel
	for _, shared := range context {
		label, err := p.sharedLabel(r, shared)
		if err != nil {
			return nil, err
		}
		labels = append(labels, label)
	}

	return labels, nil
}

func (p *panel) sharedLabel(r *web.Request, shared schema.SharedContext) (schema.SharedContextLabel, error) {
	switch {
	case shared.Record != nil:
		return p.recordLabel(r, shared.Record.Resource, shared.Record.Key)
	case shared.List != nil:
		label := schema.SharedContextLabel{Label: p.pluralLabel(r, shared.List.Resource)}
		if res := p.resourceBySlug(shared.List.Resource); res != nil && res.hasPages() && !res.isNested() {
			address := p.base(r) + "/" + shared.List.Resource
			if query := strings.TrimPrefix(shared.List.Query, "?"); query != "" {
				address += "?" + query
			}
			label.URL = &address
		}

		return label, nil
	case shared.Selection != nil:
		label := p.pluralLabel(r, shared.Selection.Resource)
		if selection := shared.Selection.Selection; !selection.All {
			label = fmt.Sprintf("%s · %d", label, len(selection.Keys))
		}

		return schema.SharedContextLabel{Label: label}, nil
	case shared.Form != nil && shared.Form.Key != nil:
		return p.recordLabel(r, shared.Form.Resource, *shared.Form.Key)
	case shared.Form != nil:
		return schema.SharedContextLabel{Label: p.trans(r, "assistant.shared.new", map[string]string{"resource": p.recordsLabel(r, shared.Form.Resource, 1)})}, nil
	case shared.Screen != nil:
		return schema.SharedContextLabel{Label: p.trans(r, "assistant.shared.screen", nil), URL: new(p.screenURL(r, shared.Screen.ID))}, nil
	}

	return schema.SharedContextLabel{}, nil
}

// recordLabel is the title of a record that the user may view, with its page, and its key else.
func (p *panel) recordLabel(r *web.Request, slug string, key schema.RecordKey) (schema.SharedContextLabel, error) {
	label := schema.SharedContextLabel{Label: key.String()}
	e, err := p.screenToolbox(r, "assistant").target(r, slug, nil, bind.OperationRead, "")
	var record any
	if err == nil {
		record, err = e.resource.find(e.within(r), key.String())
	}
	if err == nil {
		err = e.authorizeView(r, record)
	}
	if err != nil {
		if _, refused := toolErrorOf(r, err); refused {
			return label, nil
		}

		return label, err
	}
	if label.Label, err = e.title(r, record); err != nil {
		return label, err
	}
	label.URL, err = e.pageOf(r, record)

	return label, err
}

// ownTools are show-screen, and what the message shares makes the model
// reach: the shared context, and suggestions for a shared form.
func (x *run) ownTools() ([]assistant.ToolDefinition, error) {
	screen, err := screenTool(x.panel.ai.widgets)
	tools := []assistant.ToolDefinition{screen}
	if err != nil || len(x.steps.Shared) == 0 {
		return tools, err
	}
	tools = append(tools, assistant.ToolDefinition{
		Name: getSharedContext, Parameters: jsontext.Value(`{"type":"object","properties":{},"additionalProperties":false}`),
		Description: "Reads what the user shared with their message, as they may see it: a record, a list as they filtered it, the records they selected, or the form they are editing with its unsaved values. Call it before you answer about what they shared.",
	})
	if x.sharedForm() != nil {
		tools = append(tools, assistant.ToolDefinition{
			Name: suggestEdits,
			Parameters: jsontext.Value(`{"type":"object","properties":{"suggestions":{"type":"array","minItems":1,"items":{"type":"object",` +
				`"properties":{"field":{"type":"string","description":"The field's name, or an item's field by its path, as chapters.2.title."},"value":{}},` +
				`"required":["field","value"],"additionalProperties":false}}},"required":["suggestions"],"additionalProperties":false}`),
			Description: "Suggests values for fields of the form that the user shared. Nothing is saved: the user accepts or dismisses each suggestion in the form, and saves it. Suggest only fields that get-shared-context shows.",
		})
	}

	return tools, nil
}

func (x *run) sharedForm() *schema.SharedForm {
	for _, shared := range x.steps.Shared {
		if shared.Form != nil {
			return shared.Form
		}
	}

	return nil
}

// callOwn answers a call of one of the assistant's own tools, and reports
// false for a call of the toolbox's.
func (x *run) callOwn(call assistant.ToolCall) (assistant.ContentPart, bool) {
	switch call.Name {
	case showScreen:
		return x.showScreen(call), true
	case getSharedContext:
		return x.answered(call, x.readShared()), true
	case suggestEdits:
		suggestions, err := x.suggest(call.Arguments)
		if err != nil {
			return x.refused(call, x.refusal(err)), true
		}
		value, err := json.Marshal(suggestions)
		if err != nil {
			return x.refused(call, newToolError("failed", "The tool failed.")), true
		}
		output, _ := json.Marshal(schema.ToolOutput{Suggestions: &suggestions})
		x.emit(assistantstream.Event{Event: "output", ToolCallID: call.ID, Output: output})

		return assistant.ToolResult{ID: call.ID, Name: call.Name, Output: string(value)}, true
	}

	return nil, false
}

// answered tells the user that the model read what the message shared.
func (x *run) answered(call assistant.ToolCall, value jsontext.Value) assistant.ContentPart {
	output, _ := json.Marshal(schema.ToolOutput{Summary: &schema.ToolSummary{Summary: x.panel.trans(x.r, "assistant.did.shared", nil)}})
	x.emit(assistantstream.Event{Event: "output", ToolCallID: call.ID, Output: output})

	return assistant.ToolResult{ID: call.ID, Name: call.Name, Output: string(value)}
}

// The records of a shared selection of keys that the shared context reads at most.
const sharedKeys = 20

// readShared reads each thing that the message shared again, as the user, through the toolbox's tools, so that the
// gates hold: a record with get-record, a list with list-records as its query shows it, a selection's records one by
// one or its list, and a form's values among the fields that the user fills. A screen isn't read.
func (x *run) readShared() jsontext.Value {
	read := []map[string]any{}
	for _, shared := range x.steps.Shared {
		var answer jsontext.Value
		switch {
		case shared.Record != nil:
			answer = x.read(getRecord, recordArguments(shared.Record.Resource, shared.Record.Parent, shared.Record.Key))
		case shared.List != nil:
			answer = x.read(listRecords, listedArguments(shared.List.Resource, shared.List.Parent, shared.List.Query))
		case shared.Selection != nil && shared.Selection.Selection.All:
			answer = x.read(listRecords, listedArguments(shared.Selection.Resource, shared.Selection.Parent, optional.Value(shared.Selection.Query)))
		case shared.Selection != nil:
			keys := shared.Selection.Selection.Keys
			records := make([]jsontext.Value, 0, min(len(keys), sharedKeys))
			for _, key := range keys[:min(len(keys), sharedKeys)] {
				records = append(records, x.read(getRecord, recordArguments(shared.Selection.Resource, shared.Selection.Parent, schema.StringKey(key))))
			}
			answer, _ = json.Marshal(map[string]any{"records": records, "count": len(keys)})
		case shared.Form != nil:
			answer = x.readForm(shared.Form)
		case shared.Screen != nil:
			answer, _ = newToolError("unsupported", "A shared screen can't be read in this conversation.").json()
		}
		read = append(read, map[string]any{"shared": sharedIdentity(shared), "read": answer})
	}
	encoded, _ := json.Marshal(map[string]any{"shared": read})

	return encoded
}

// sharedIdentity names what a message shared: its type, its resource and its record, its list's table as its read
// takes it, its selection, or its screen. Neither a list's whole address, which may carry what isn't the table's, nor
// a form's values travel in it, since only the read of the form's fields that the user fills does.
func sharedIdentity(shared schema.SharedContext) map[string]any {
	identity := map[string]any{}
	place := func(kind, resource string, parent *schema.RecordKey) {
		identity["type"], identity["resource"] = kind, resource
		if parent != nil {
			identity["parent"] = parent
		}
	}
	switch {
	case shared.Record != nil:
		place("record", shared.Record.Resource, shared.Record.Parent)
		identity["key"] = shared.Record.Key
	case shared.List != nil:
		place("list", shared.List.Resource, shared.List.Parent)
		tableState(identity, shared.List.Query)
	case shared.Selection != nil:
		place("selection", shared.Selection.Resource, shared.Selection.Parent)
		if shared.Selection.Selection.All {
			identity["all"], identity["except"] = true, shared.Selection.Selection.Except
			tableState(identity, optional.Value(shared.Selection.Query))
		} else {
			identity["keys"] = shared.Selection.Selection.Keys
		}
	case shared.Form != nil:
		place("form", shared.Form.Resource, shared.Form.Parent)
		if shared.Form.Key != nil {
			identity["key"] = shared.Form.Key
		}
	case shared.Screen != nil:
		identity["type"], identity["id"] = "screen", shared.Screen.ID
	}

	return identity
}

// read is a read of the toolbox's for the shared context: its answer, or its error, as the model reads either.
func (x *run) read(name string, arguments map[string]any) jsontext.Value {
	tool, _ := assistantTool(name)
	encoded, err := json.Marshal(arguments)
	if err == nil {
		var reply toolReply
		reply, err = x.toolbox().call(x.r, tool, encoded, func(*web.Request) (bool, error) { return false, nil })
		if err == nil && reply.proposal == nil {
			return reply.value
		}
		if err == nil {
			err = newToolError("unsupported", "Nothing to read.")
		}
	}
	refusal, ok := toolErrorOf(x.r, err)
	if !ok {
		x.r.Report(err)
		refusal = newToolError("failed", "The record couldn't be read.")
	}
	// The shared context's read succeeds whole, with this refusal inside it, which the log still hears of.
	x.logRefusal(refusal)
	value, _ := refusal.json()

	return value
}

func recordArguments(resource string, parent *schema.RecordKey, key schema.RecordKey) map[string]any {
	arguments := map[string]any{"resource": resource, "key": key}
	if parent != nil {
		arguments["parent"] = parent
	}

	return arguments
}

// tableState puts into identity what a list's address says of its table, as list-records takes it.
func tableState(identity map[string]any, query string) {
	for name, value := range listedArguments("", nil, query) {
		if name != "resource" {
			identity[name] = value
		}
	}
}

// listedArguments are the arguments of list-records that read a list as its query string shows it: its tab, its
// search, its filters, its sort and its group.
func listedArguments(resource string, parent *schema.RecordKey, query string) map[string]any {
	arguments := map[string]any{"resource": resource}
	if parent != nil {
		arguments["parent"] = parent
	}
	asked, _ := url.ParseQuery(strings.TrimPrefix(query, "?"))
	for _, name := range []string{"tab", "search", "sort", "group"} {
		if value := asked.Get(name); value != "" {
			arguments[name] = value
		}
	}
	filters := map[string]any{}
	for _, param := range slices.Sorted(maps.Keys(asked)) {
		if segments, ok := filterSegments(param); ok {
			placeFilter(filters, segments, asked[param])
		}
	}
	if len(filters) > 0 {
		arguments["filters"] = filters
	}

	return arguments
}

// filterSegments are the names in the brackets of a filter's parameter, filter[stage][] as stage and "".
func filterSegments(param string) ([]string, bool) {
	rest, ok := strings.CutPrefix(param, "filter")
	var segments []string
	for ok && rest != "" {
		var segment string
		if rest, ok = strings.CutPrefix(rest, "["); ok {
			segment, rest, ok = strings.Cut(rest, "]")
			segments = append(segments, segment)
		}
	}

	return segments, ok && len(segments) > 0 && segments[0] != ""
}

// placeFilter sets a filter's value at its segments: a value, a list for [] and an object for a name. A filter that
// a page sends empty beside its values keeps them.
func placeFilter(into map[string]any, segments, values []string) {
	name, rest := segments[0], segments[1:]
	switch {
	case len(rest) == 0:
		if _, set := into[name]; !set && len(values) > 0 {
			into[name] = values[len(values)-1]
		}
	case len(rest) == 1 && rest[0] == "":
		into[name] = values
	default:
		inner, ok := into[name].(map[string]any)
		if !ok {
			inner = map[string]any{}
			into[name] = inner
		}
		placeFilter(inner, rest, values)
	}
}

// readForm is a shared form's values among the fields that the user fills, without the hidden ones, the passwords
// and the files, once the toolbox lets the user write the form's resource.
func (x *run) readForm(form *schema.SharedForm) jsontext.Value {
	e, err := x.formTarget(form)
	if err != nil {
		refusal, ok := toolErrorOf(x.r, err)
		if !ok {
			x.r.Report(err)
			refusal = newToolError("failed", "The form couldn't be read.")
		}
		x.logRefusal(refusal)
		value, _ := refusal.json()

		return value
	}
	operation := schema.OperationCreate
	if form.Key != nil {
		operation = schema.OperationEdit
	}
	kept := map[string]jsontext.Value{}
	takes, _, err := e.writeSchema(e.within(x.r), operation)
	if err == nil {
		for name, value := range form.Values {
			property, ok := takes.properties[name].(map[string]any)
			if ok && property["writeOnly"] != true && property["contentMediaType"] == nil {
				if shared, err := withoutSecrets(value, property); err == nil {
					kept[name] = shared
				}
			}
		}
	}
	value, _ := json.Marshal(map[string]any{"values": kept})

	return value
}

// withoutSecrets takes the secret inputs of a list's items, of a block and of a related record out of value, which
// described describes, whatever the page sent.
func withoutSecrets(value jsontext.Value, described map[string]any) (jsontext.Value, error) {
	var err error
	for _, name := range []string{"anyOf", "oneOf"} {
		branches, _ := described[name].([]any)
		for _, branch := range branches {
			if branch, ok := branch.(map[string]any); ok && mayDescribe(branch, value) {
				if value, err = withoutSecrets(value, branch); err != nil {
					return nil, err
				}
			}
		}
	}
	switch value.Kind() {
	case '[':
		each, ok := described["items"].(map[string]any)
		if !ok {
			return value, nil
		}
		var items []jsontext.Value
		if err := json.Unmarshal(value, &items); err != nil {
			return nil, err
		}
		for i, item := range items {
			if items[i], err = withoutSecrets(item, each); err != nil {
				return nil, err
			}
		}
		return json.Marshal(items)
	case '{':
		properties, _ := described["properties"].(map[string]any)
		others, _ := described["additionalProperties"].(map[string]any)
		if properties == nil && others == nil {
			return value, nil
		}
		var members map[string]jsontext.Value
		if err := json.Unmarshal(value, &members); err != nil {
			return nil, err
		}
		for name, member := range members {
			property, ok := properties[name].(map[string]any)
			if !ok {
				property = others
			}
			if property["writeOnly"] == true {
				delete(members, name)
			} else if members[name], err = withoutSecrets(member, property); err != nil {
				return nil, err
			}
		}
		return json.Marshal(members, json.Deterministic(true))
	}

	return value, nil
}

// mayDescribe tells a builder's blocks apart by the type that each names.
func mayDescribe(branch map[string]any, value jsontext.Value) bool {
	properties, ok := branch["properties"].(map[string]any)
	if !ok || value.Kind() != '{' {
		return true
	}
	var members map[string]any
	if json.Unmarshal(value, &members) != nil {
		return false
	}
	for name, property := range properties {
		if property, ok := property.(map[string]any); ok && property["const"] != nil && property["const"] != members[name] {
			return false
		}
	}

	return true
}

// formTarget is the resource of a shared form as its write reaches it: an update's for a record's form, a create's
// for another.
func (x *run) formTarget(form *schema.SharedForm) (exposed, error) {
	kind := bind.OperationCreate
	if form.Key != nil {
		kind = bind.OperationUpdate
	}
	var parent *recordKey
	if form.Parent != nil {
		parent = new(recordKey(form.Parent.String()))
	}

	return x.toolbox().target(x.r, form.Resource, parent, kind, "")
}

// suggest checks the model's suggestions for the shared form, as its input.
func (x *run) suggest(arguments jsontext.Value) (schema.EditSuggestions, error) {
	var asked struct {
		Suggestions []suggestedValue `json:"suggestions"`
	}
	if err := json.Unmarshal(arguments, &asked); err != nil || len(asked.Suggestions) == 0 {
		return schema.EditSuggestions{}, newToolError("invalid_arguments", "Name each field and its value in suggestions.")
	}
	form := x.sharedForm()
	if form == nil {
		return schema.EditSuggestions{}, newToolError("invalid", "The message shares no form to suggest values for.")
	}
	e, err := x.formTarget(form)
	if err != nil {
		return schema.EditSuggestions{}, err
	}
	var record any
	if form.Key != nil {
		found, err := e.resource.find(e.within(x.r), form.Key.String())
		if err != nil {
			return schema.EditSuggestions{}, err
		}
		record = found
	}

	return e.checkSuggestions(x.r, record, form.Key, form.Values, asked.Suggestions)
}
