package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/assistantstream"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

const showScreen = "show-screen"

// screenTool is show-screen, which every run lists, with the widgets that the panel offers. Its parts' members lie side by
// side, in few of the model's tokens, and the server checks each part by its type.
func screenTool(offered []bind.Widget) (assistant.ToolDefinition, error) {
	parameters, err := json.Marshal(screenInput(offered), json.Deterministic(true))

	return assistant.ToolDefinition{Name: showScreen, Parameters: parameters, Description: showScreenDescription}, err
}

type toolSchema = map[string]any

func screenInput(offered []bind.Widget) toolSchema {
	object := func(required []string, properties toolSchema) toolSchema {
		return toolSchema{"type": "object", "required": required, "additionalProperties": false, "properties": properties}
	}
	words := func(least, most int) toolSchema {
		described := toolSchema{"type": "string", "maxLength": most}
		if least > 0 {
			described["minLength"] = least
		}

		return described
	}
	text, key := toolSchema{"type": "string"}, toolSchema{"type": []string{"string", "integer"}}
	days := toolSchema{"type": "integer", "minimum": 1, "maximum": 366}
	aggregate := toolSchema{"enum": []schema.ScreenAggregate{schema.ScreenAggregateCount, schema.ScreenAggregateSum, schema.ScreenAggregateAvg, schema.ScreenAggregateMin, schema.ScreenAggregateMax}}
	query := toolSchema{"resource": text, "parent": key, "tab": text, "lens": text, "search": words(0, 1000), "filters": toolSchema{"type": "object"}}
	stat := toolSchema{"label": words(1, 120), "aggregate": aggregate, "column": text, "date": text, "days": days}
	maps.Copy(stat, query)
	kinds := []schema.ScreenPartKind{schema.ScreenPartKindTable, schema.ScreenPartKindStats, schema.ScreenPartKindChart, schema.ScreenPartKindRecord, schema.ScreenPartKindText}
	part := toolSchema{
		"width":     toolSchema{"enum": []schema.ScreenPartWidth{schema.ScreenPartWidthFull, schema.ScreenPartWidthHalf, schema.ScreenPartWidthThird}},
		"heading":   words(0, 120),
		"sort":      text,
		"group":     text,
		"columns":   toolSchema{"type": "array", "minItems": 1, "items": text},
		"per_page":  toolSchema{"type": "integer", "minimum": 1, "maximum": maxExposedPage},
		"stats":     toolSchema{"type": "array", "minItems": 1, "maxItems": 6, "items": object([]string{"label", "resource", "aggregate"}, stat)},
		"chart":     toolSchema{"enum": []schema.ScreenChartType{schema.ScreenChartTypeLine, schema.ScreenChartTypeBar, schema.ScreenChartTypeArea, schema.ScreenChartTypePie}},
		"aggregate": aggregate,
		"column":    text,
		"date":      text,
		"interval":  toolSchema{"enum": []schema.ScreenInterval{schema.ScreenIntervalDay, schema.ScreenIntervalWeek, schema.ScreenIntervalMonth, schema.ScreenIntervalYear}},
		"last":      days,
		"by":        text,
		"key":       key,
		"text":      words(1, 5000),
	}
	maps.Copy(part, query)
	if len(offered) > 0 {
		kinds = append(kinds, schema.ScreenPartKindWidget)
		part["widget"] = toolSchema{"enum": namesOf(offered, func(widget bind.Widget) string { return widget.Name })}
	}
	part["type"] = toolSchema{"enum": kinds}

	return object([]string{"title", "parts"}, toolSchema{
		"title": words(1, 120), "description": words(0, 500),
		"parts": toolSchema{"type": "array", "minItems": 1, "maxItems": 12, "items": object([]string{"type"}, part)},
	})
}

const showScreenDescription = "Shows the user a screen of tables, figures, charts, records, texts and the panel's widgets. " +
	"A part carries a query, never data: a `resource` with what its list takes, as describe-resources gives it. " +
	"The panel reads each part as the user and answers with the figures that the screen shows, which you quote as they are. " +
	"`column` is what every `aggregate` but `count` computes over. " +
	"A stat with a `date` column covers its last `days`. " +
	"A chart takes either a `date` column, with an `interval` and how many of them in `last`, or a column to group `by`. " +
	"A record takes its `key`, and a text its Markdown in `text`. " +
	"A fault names its path, such as `parts[1].date`: correct that part and show the screen again."

// screenFault is a fault of a screen, which the model corrects by its path.
type screenFault struct {
	Path    string `json:"path"`
	Message string `json:"message"`
}

func screenRefusal(faults validation.Errors) *toolError {
	listed := []screenFault{}
	var said []string
	for _, fault := range faults {
		for _, message := range fault.Messages {
			listed = append(listed, screenFault{Path: fault.Field, Message: message})
			said = append(said, fault.Field+": "+message)
		}
	}

	return newToolError("invalid", "The screen isn't valid. %s", strings.Join(said, " ")).with("faults", listed)
}

// screenAnswer is what the model reads of a screen that the user sees: its page, and each part's figures.
type screenAnswer struct {
	URL   string      `json:"url"`
	Parts []shownPart `json:"parts"`
}

type shownPart struct {
	Path    string                `json:"path"`
	Type    schema.ScreenPartKind `json:"type"`
	Figures []screenFigure        `json:"figures,omitzero"`
	Count   *int64                `json:"count,omitzero"`
	Keys    []string              `json:"keys,omitzero"`
}

type screenFigure struct {
	Label  string               `json:"label"`
	Value  jsontext.Value       `json:"value"`
	Format *schema.NumberFormat `json:"format,omitzero"`
}

// shown is what part's data shows its viewer, as the model reads it: a stat's or a point's value, a table's count and
// the keys of its first page.
func shown(path string, kind schema.ScreenPartKind, data schema.ScreenPartData) (shownPart, error) {
	part := shownPart{Path: path, Type: kind}
	switch {
	case data.Stats != nil:
		for _, stat := range data.Stats.Stats.Stats {
			part.Figures = append(part.Figures, screenFigure{Label: stat.Label, Value: stat.Value, Format: stat.Numeric})
		}
	case data.Chart != nil:
		chart := data.Chart.Chart
		for i, label := range chart.Labels {
			value, err := json.Marshal(chart.Datasets[0].Data[i])
			if err != nil {
				return part, err
			}
			part.Figures = append(part.Figures, screenFigure{Label: label, Value: value, Format: chart.YAxis})
		}
	case data.Table != nil:
		var page struct {
			Total *int64                  `json:"total"`
			Data  []schema.ResourceRecord `json:"data"`
		}
		if err := remarshal(data.Table.Table.Records, &page); err != nil {
			return part, err
		}
		part.Count, part.Keys = page.Total, []string{}
		for _, row := range page.Data {
			if key, ok := textIn(row["$key"]); ok {
				part.Keys = append(part.Keys, key)
			}
		}
	}

	return part, nil
}

// showScreen shows the user the screen that call composes, resolved as the user, and tells the model its figures. A
// fault refuses the whole screen, with each fault's path.
func (x *run) showScreen(call assistant.ToolCall) assistant.ContentPart {
	result, err := x.composeScreen(call)
	// The model reads the screen's figures, and the user its records.
	x.toolbox().tell(x.r, showScreen, nil, outcomeOf(x.r, err), 0)
	if err != nil {
		return x.refused(call, x.refusal(err))
	}

	return result
}

func (x *run) composeScreen(call assistant.ToolCall) (assistant.ContentPart, error) {
	var screen schema.Screen
	if err := json.Unmarshal(call.Arguments, &screen); err != nil {
		return nil, newToolError("invalid_arguments", "The screen isn't valid JSON of show-screen's schema: %s.", err.Error())
	}
	base := x.panel.callScreenURL(x.r, x.conversation, call.ID)
	parts, faults := x.panel.screenToolbox(x.r, "assistant:"+x.conversation).resolveScreen(x.r, screen, base)
	if len(faults) > 0 {
		return nil, screenRefusal(faults)
	}
	view := schema.ScreenView{Title: screen.Title, Description: screen.Description, URL: new(base), Parts: make([]schema.ScreenPartView, len(parts))}
	answer := screenAnswer{URL: base, Parts: make([]shownPart, len(parts))}
	for i, part := range parts {
		view.Parts[i] = part.view
		answer.Parts[i] = shownPart{Path: fmt.Sprintf("parts[%d]", i), Type: part.view.Type}
		if part.data == nil {
			continue
		}
		data, err := part.data(listRequest(x.r, nil))
		if err == nil {
			answer.Parts[i], err = shown(answer.Parts[i].Path, part.view.Type, data)
		}
		if err != nil {
			return nil, err
		}
	}
	output, _ := json.Marshal(schema.ToolOutput{Screen: &schema.ScreenOutput{Screen: view}})
	// The row holds the call's output before the browser reads it, since the screen's parts, which the browser asks for
	// from any server, answer only a call that showed its screen.
	event := assistantstream.Event{Event: "output", ToolCallID: call.ID, Output: output}
	x.keep(event)
	x.write(x.r)
	x.live.publish(event, false)
	value, _ := json.Marshal(answer)

	return assistant.ToolResult{ID: call.ID, Name: call.Name, Output: string(value)}, nil
}

func (p *panel) callScreenURL(r *web.Request, conversation, call string) string {
	return p.base(r) + "/assistant/conversations/" + url.PathEscape(conversation) + "/calls/" + url.PathEscape(call) + "/screen"
}

// callScreen is the screen that a call of the user's conversation that the request names composed, as it called
// show-screen.
func (p *panel) callScreen(r *web.Request) (schema.Screen, string, error) {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return schema.Screen{}, "", err
	}
	screen, err := p.calledScreen(r, conversation.ID, r.PathValue("call"))

	return screen, conversation.ID, err
}

// calledScreen is the screen that the call called of the conversation conversation showed the user, which the caller
// found as the user's, or a 404: a call that was refused, or that its run never got to, showed none.
func (p *panel) calledScreen(r *web.Request, conversation, called string) (schema.Screen, error) {
	messages, err := p.ai.conversations.Messages(r, conversation, shownMessages)
	if err != nil {
		return schema.Screen{}, err
	}
	for _, message := range messages {
		var steps runSteps
		if len(message.Steps) == 0 || json.Unmarshal(message.Steps, &steps) != nil {
			continue
		}
		if !slices.ContainsFunc(steps.Events, func(event assistantstream.Event) bool { return event.Event == "output" && event.ToolCallID == called }) {
			continue
		}
		for _, step := range steps.Messages {
			for _, content := range step.Content {
				if call, ok := content.(assistant.ToolCall); ok && call.ID == called && call.Name == showScreen {
					var screen schema.Screen
					return screen, json.Unmarshal(call.Arguments, &screen)
				}
			}
		}
	}

	return schema.Screen{}, web.Errorf(http.StatusNotFound, "Not Found")
}

// askedPart is the part of screen that the route's index names, which only a screen within its contract has, as its
// whole page reads it.
func askedPart(r *web.Request, screen schema.Screen) (schema.ScreenPart, bool) {
	index, err := strconv.Atoi(r.PathValue("part"))
	if err != nil || index < 0 || index >= len(screen.Parts) || len(contractFaults(r, contract.DefinitionScreen, screen, "screen")) > 0 {
		return schema.ScreenPart{}, false
	}

	return screen.Parts[index], true
}

// showCallScreen answers a call's screen as a page, as the user sees it now.
func (p *panel) showCallScreen(r *web.Request) *web.Response {
	screen, conversation, err := p.callScreen(r)
	if err != nil {
		return web.Fail(err)
	}
	base := p.callScreenURL(r, conversation, r.PathValue("call"))
	parts, _ := p.screenToolbox(r, "assistant:"+conversation).resolveScreen(r, screen, base)
	view := schema.ScreenView{Title: screen.Title, Description: screen.Description, URL: new(base), Parts: make([]schema.ScreenPartView, len(parts))}
	for i, part := range parts {
		view.Parts[i] = p.seenPart(r, part)
	}

	return pages.Render(pages.ScreensShow{Source: &schema.ScreenSource{ConversationID: conversation, ToolCallID: r.PathValue("call")}, View: view}, nil)
}

// seenPart is part as its viewer sees it now, a notice in place of a part that something gone or closed to them keeps
// from them, which names nothing that they may not see.
func (p *panel) seenPart(r *web.Request, part resolvedPart) schema.ScreenPartView {
	if len(part.faults) == 0 {
		return part.view
	}

	return schema.ScreenPartView{Type: schema.ScreenPartKindNotice, Text: new(p.trans(r, "screens.part.unavailable", nil)), Width: part.view.Width}
}

// showCallScreenPart answers the data of a part of a call's screen, as the user sees it now.
func (p *panel) showCallScreenPart(r *web.Request) *web.Response {
	screen, conversation, err := p.callScreen(r)
	if err != nil {
		return web.Fail(err)
	}
	asked, ok := askedPart(r, screen)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	toolbox := p.screenToolbox(r, "assistant:"+conversation)
	part := toolbox.resolvePart(r, asked)
	if len(part.faults) > 0 || part.data == nil {
		return web.Abort(http.StatusNotFound)
	}
	data, err := part.data(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(data)
}

// resolvedScreen is screen, as JSON, as the user on r sees it, with each fault by its path, as show-screen resolves it.
func (p *panel) resolvedScreen(r *web.Request, screen jsontext.Value) (schema.ScreenView, []testhook.ScreenFault, error) {
	var read schema.Screen
	if err := json.Unmarshal(screen, &read); err != nil {
		return schema.ScreenView{}, nil, err
	}
	parts, faults := p.screenToolbox(r, "screen:test").resolveScreen(r, read, p.base(r)+"/screens/resolved")
	view := schema.ScreenView{Title: read.Title, Description: read.Description, Parts: make([]schema.ScreenPartView, len(parts))}
	for i, part := range parts {
		view.Parts[i] = part.view
	}
	var found []testhook.ScreenFault
	for _, fault := range faults {
		for _, message := range fault.Messages {
			found = append(found, testhook.ScreenFault{Path: fault.Field, Message: message})
		}
	}

	return view, found, nil
}
