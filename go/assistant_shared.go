package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The assistant's own tools, beside the toolbox's.
const (
	getSharedContext = "get-shared-context"
	suggestEdits     = "suggest-edits"
)

// ownTools are show-screen, and what the message shares makes the model
// reach: the shared context, and suggestions for a shared form.
func (x *run) ownTools() []assistant.ToolDefinition {
	tools := []assistant.ToolDefinition{screenTool(x.panel.ai.widgets)}
	if len(x.steps.Shared) == 0 {
		return tools
	}
	tools = append(tools, assistant.ToolDefinition{
		Name: getSharedContext, Parameters: jsontext.Value(`{"type":"object","properties":{},"additionalProperties":false}`),
		Description: "Reads what the user shared with the message: a record, a list, a selection of records, a form with the values that the user typed, or a screen. Call it when the message speaks of \"this\" page, record or form.",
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

	return tools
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
			refusal, ok := toolErrorOf(x.r, err)
			if !ok {
				refusal = newToolError("invalid_arguments", "%s", err.Error())
			}
			return x.refused(call, refusal), true
		}
		value, err := json.Marshal(suggestions)
		if err != nil {
			return x.refused(call, newToolError("failed", "The tool failed.")), true
		}
		output, _ := json.Marshal(schema.ToolOutput{Suggestions: &suggestions})
		x.emit(runEvent{Event: "output", ToolCallID: call.ID, Output: output})

		return assistant.ToolResult{ID: call.ID, Name: call.Name, Output: string(value)}, true
	}

	return nil, false
}

// answered tells the user that the model read what the message shared.
func (x *run) answered(call assistant.ToolCall, value jsontext.Value) assistant.ContentPart {
	output, _ := json.Marshal(schema.ToolOutput{Summary: &schema.ToolSummary{Summary: x.panel.trans(x.r, "assistant.did.shared", nil)}})
	x.emit(runEvent{Event: "output", ToolCallID: call.ID, Output: output})

	return assistant.ToolResult{ID: call.ID, Name: call.Name, Output: string(value)}
}

// readShared reads each thing that the message shared again, as the user:
// a record through get-record, so that what the user can't read isn't
// there, and a form's values among the fields that the user fills alone.
func (x *run) readShared() jsontext.Value {
	read := []any{}
	for _, shared := range x.steps.Shared {
		switch {
		case shared.Record != nil:
			arguments, _ := json.Marshal(map[string]any{"resource": shared.Record.Resource, "key": shared.Record.Key, "parent": shared.Record.Parent})
			item := map[string]any{"type": "record", "resource": shared.Record.Resource}
			tool, _ := assistantTool(getRecord)
			reply, err := x.toolbox().call(x.r, tool, arguments, func(*web.Request) (bool, error) { return false, nil })
			if err != nil {
				item["error"] = "The user may not read this record."
			} else {
				item["record"] = reply.value
			}
			read = append(read, item)
		case shared.List != nil:
			read = append(read, map[string]any{"type": "list", "resource": shared.List.Resource, "query": shared.List.Query})
		case shared.Selection != nil:
			read = append(read, map[string]any{"type": "selection", "resource": shared.Selection.Resource, "selection": shared.Selection.Selection, "query": shared.Selection.Query})
		case shared.Form != nil:
			read = append(read, map[string]any{"type": "form", "resource": shared.Form.Resource, "key": shared.Form.Key, "values": x.formValues(shared.Form)})
		case shared.Screen != nil:
			read = append(read, map[string]any{"type": "screen", "screen": shared.Screen})
		}
	}
	encoded, _ := json.Marshal(read)

	return encoded
}

// formValues are a shared form's values of the fields that the user fills,
// without the hidden ones, the passwords and the files.
func (x *run) formValues(form *schema.SharedForm) map[string]jsontext.Value {
	kept := map[string]jsontext.Value{}
	res := x.panel.resourceBySlug(form.Resource)
	if res == nil {
		return kept
	}
	operation := schema.OperationCreate
	if form.Key != nil {
		operation = schema.OperationEdit
	}
	e := exposed{panel: x.panel, resource: res, at: bind.InterfaceAI}
	takes, _, err := e.writeSchema(e.within(x.r), operation)
	if err != nil {
		return kept
	}
	for name, value := range form.Values {
		property, ok := takes.properties[name].(map[string]any)
		if !ok || property["writeOnly"] == true || property["contentMediaType"] != nil {
			continue
		}
		kept[name] = value
	}

	return kept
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
	res := x.panel.resourceBySlug(form.Resource)
	if res == nil {
		return schema.EditSuggestions{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	e := exposed{panel: x.panel, resource: res, at: bind.InterfaceAI}
	var record any
	if form.Key != nil {
		found, err := res.find(e.within(x.r), form.Key.String())
		if err != nil {
			return schema.EditSuggestions{}, err
		}
		record = found
	}

	return e.checkSuggestions(x.r, record, form.Key, form.Values, asked.Suggestions)
}
