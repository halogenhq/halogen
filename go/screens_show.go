package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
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

// The screen as show-screen takes it, with the parts' members side by side, which the server checks by each part's type.
var screenParameters = jsontext.Value(`{"type":"object","additionalProperties":false,"required":["title","parts"],"properties":{` +
	`"title":{"type":"string","minLength":1,"maxLength":120},` +
	`"description":{"type":"string","maxLength":500},` +
	`"parts":{"type":"array","minItems":1,"maxItems":12,"items":{"type":"object","required":["type"],"properties":{` +
	`"type":{"enum":["table","stats","chart","record","widget","text"]},` +
	`"width":{"enum":["full","half","third"]},` +
	`"heading":{"type":"string","maxLength":120},` +
	`"resource":{"type":"string","description":"A resource's slug, from describe-resources."},` +
	`"parent":{"type":"string","description":"For a nested resource, the key of the parent record."},` +
	`"tab":{"type":"string","description":"A tab from describe-resources, by name."},` +
	`"lens":{"type":"string","description":"A lens from describe-resources, by name, in place of a tab."},` +
	`"search":{"type":"string","maxLength":1000},` +
	`"filters":{"type":"object","description":"Values by filter name, as list-records takes them."},` +
	`"sort":{"type":"string","description":"A table's columns apart by commas, each after a - for a descending order."},` +
	`"group":{"type":"string"},` +
	`"columns":{"type":"array","items":{"type":"string"},"minItems":1,"description":"A table's columns, the list's own unless set."},` +
	`"per_page":{"type":"integer","minimum":1,"maximum":50},` +
	`"stats":{"type":"array","minItems":1,"maxItems":6,"items":{"type":"object","required":["label","resource","aggregate"],"properties":{` +
	`"label":{"type":"string","minLength":1,"maxLength":120},"resource":{"type":"string"},"parent":{"type":"string"},"tab":{"type":"string"},"lens":{"type":"string"},` +
	`"search":{"type":"string","maxLength":1000},"filters":{"type":"object"},"aggregate":{"enum":["count","sum","avg","min","max"]},` +
	`"column":{"type":"string"},"date":{"type":"string"},"days":{"type":"integer","minimum":1,"maximum":366}}}},` +
	`"chart":{"enum":["line","bar","area","pie"]},` +
	`"aggregate":{"enum":["count","sum","avg","min","max"]},` +
	`"column":{"type":"string","description":"The number column that sum, avg, min and max compute over. count takes none."},` +
	`"date":{"type":"string","description":"A chart's date column, bucketed by interval over the last buckets."},` +
	`"interval":{"enum":["day","week","month","year"]},` +
	`"last":{"type":"integer","minimum":1,"maximum":366},` +
	`"by":{"type":"string","description":"A chart's column whose values name a group each, in place of date."},` +
	`"key":{"type":"string","description":"A record's key."},` +
	`"widget":{"type":"string","description":"A widget that the panel offers, by name, with its filters' values in filters."},` +
	`"text":{"type":"string","minLength":1,"maxLength":5000,"description":"A text's Markdown."}}}}}}`)

// screenTool is show-screen, which every run lists, with the widgets that the panel offers.
func screenTool(offered []bind.Widget) assistant.ToolDefinition {
	description := "Shows the user a screen of up to 12 parts, each a table, a row of stats, a chart, a record, a widget or a text, over the resources that describe-resources lists. " +
		"A part carries a query, never data: a resource with its tab or lens, search and filters as list-records takes them, an aggregate (count, sum, avg, min or max) and its number column, " +
		"and for a chart either a date column with an interval and how many buckets, or a column to group `by`. The answer gives each part's figures as the user sees them: quote those."
	if len(offered) > 0 {
		names := make([]string, len(offered))
		for i, widget := range offered {
			names[i] = "`" + widget.Name + "`"
		}
		description += " The widgets that a widget part shows: " + strings.Join(names, ", ") + "."
	}

	return assistant.ToolDefinition{
		Name: showScreen, Parameters: screenParameters, Description: description,
	}
}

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
	var screen schema.Screen
	if err := json.Unmarshal(call.Arguments, &screen); err != nil {
		return x.refused(call, newToolError("invalid_arguments", "The screen isn't valid JSON of show-screen's schema: %s.", err.Error()))
	}
	base := x.panel.callScreenURL(x.r, x.conversation, call.ID)
	parts, faults := x.panel.screenToolbox(x.r, "assistant:"+x.conversation).resolveScreen(x.r, screen, base)
	if len(faults) > 0 {
		return x.refused(call, screenRefusal(faults))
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
			return x.refused(call, x.refusal(err))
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

	return assistant.ToolResult{ID: call.ID, Name: call.Name, Output: string(value)}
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
