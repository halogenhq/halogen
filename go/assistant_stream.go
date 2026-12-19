package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"

	"halogenhq.dev/halogen/schema"
)

// A runEvent is what happens in a run, in the form of
// conformance/assistant/streams: the stream writes its chunks, and the row
// keeps the message that they build.
type runEvent struct {
	Event      string                              `json:"event"`
	MessageID  string                              `json:"messageId,omitzero"`
	Metadata   *schema.ConversationMessageMetadata `json:"metadata,omitzero"`
	ID         string                              `json:"id,omitzero"`
	Delta      string                              `json:"delta,omitzero"`
	ToolCallID string                              `json:"toolCallId,omitzero"`
	ToolName   string                              `json:"toolName,omitzero"`
	Title      string                              `json:"title,omitzero"`
	Input      jsontext.Value                      `json:"input,omitzero"`
	Output     jsontext.Value                      `json:"output,omitzero"`
	ErrorText  string                              `json:"errorText,omitzero"`
	ApprovalID string                              `json:"approvalId,omitzero"`
	Proposal   *schema.Proposal                    `json:"proposal,omitzero"`
	Approved   bool                                `json:"approved,omitzero"`
	Reason     string                              `json:"reason,omitzero"`
	Seconds    int64                               `json:"seconds,omitzero"`
}

// A chunker writes a run's events as the AI SDK's chunks: a text's
// text-start before its first delta, and its text-end once another part or
// the step's end follows.
type chunker struct {
	text string
}

func (c *chunker) chunks(event runEvent) ([]schema.MessageChunk, error) {
	var chunks []schema.MessageChunk
	if c.text != "" && (event.Event != "text" || event.ID != c.text) {
		chunks = append(chunks, schema.MessageChunk{TextEnd: &schema.TextEndChunk{ID: c.text}})
		c.text = ""
	}
	var chunk schema.MessageChunk
	switch event.Event {
	case "start":
		chunk.Start = &schema.StartChunk{MessageID: event.MessageID, MessageMetadata: metadataOf(event)}
	case "step-start":
		chunk.StartStep = &schema.StartStepChunk{}
	case "text":
		if c.text == "" {
			c.text = event.ID
			chunks = append(chunks, schema.MessageChunk{TextStart: &schema.TextStartChunk{ID: event.ID}})
		}
		chunk.TextDelta = &schema.TextDeltaChunk{ID: event.ID, Delta: event.Delta}
	case "call":
		input, err := callInput(event)
		if err != nil {
			return nil, err
		}
		chunk.ToolInputAvailable = &schema.ToolInputAvailableChunk{
			ToolCallID: event.ToolCallID, ToolName: event.ToolName, Input: input, Dynamic: true, Title: textOrNone(event.Title),
		}
	case "proposal":
		chunk.ToolApprovalRequest = &schema.ToolApprovalRequestChunk{ToolCallID: event.ToolCallID, ApprovalID: event.ApprovalID, ApprovalDescriptor: *event.Proposal}
	case "answer":
		chunk.ToolApprovalResponse = &schema.ToolApprovalResponseChunk{ApprovalID: event.ApprovalID, Approved: event.Approved, Reason: textOrNone(event.Reason)}
	case "output":
		var output schema.ToolOutput
		if err := json.Unmarshal(event.Output, &output); err != nil {
			return nil, err
		}
		chunk.ToolOutputAvailable = &schema.ToolOutputAvailableChunk{ToolCallID: event.ToolCallID, Output: output}
	case "failure":
		chunk.ToolOutputError = &schema.ToolOutputErrorChunk{ToolCallID: event.ToolCallID, ErrorText: event.ErrorText}
	case "denied":
		chunk.ToolOutputDenied = &schema.ToolOutputDeniedChunk{ToolCallID: event.ToolCallID}
	case "status":
		chunk.MessageMetadata = &schema.MessageMetadataChunk{MessageMetadata: metadataOf(event)}
	case "step-end":
		chunk.FinishStep = &schema.FinishStepChunk{}
	case "wait":
		chunk.Wait = &schema.WaitChunk{Data: schema.Wait{Seconds: event.Seconds}, Transient: true}
	case "error":
		chunk.Error = &schema.ErrorChunk{ErrorText: event.ErrorText}
	case "stop":
		chunk.Abort = &schema.AbortChunk{Reason: textOrNone(event.Reason)}
	case "end":
		chunk.Finish = &schema.FinishChunk{MessageMetadata: metadataOf(event)}
	}

	return append(chunks, chunk), nil
}

// An answer builds the message that a run's events tell, as core's reader
// builds it from their chunks, which the row keeps.
type answer struct {
	message schema.ConversationMessage
	// text is the part that the open text writes to, by its ID.
	text   string
	textAt int
}

func (a *answer) apply(event runEvent) error {
	if a.text != "" && (event.Event != "text" || event.ID != a.text) {
		a.message.Parts[a.textAt].Text.State = schema.TextStateDone
		a.text = ""
	}
	switch event.Event {
	case "start":
		a.message = schema.ConversationMessage{ID: event.MessageID, Role: schema.MessageRoleAssistant, Metadata: metadataOf(event), Parts: []schema.ConversationPart{}}
	case "status", "end":
		a.message.Metadata = metadataOf(event)
	case "step-start":
		a.message.Parts = append(a.message.Parts, schema.ConversationPart{StepStart: &schema.StepStartMessagePart{}})
	case "text":
		if a.text == "" {
			a.text, a.textAt = event.ID, len(a.message.Parts)
			a.message.Parts = append(a.message.Parts, schema.ConversationPart{Text: &schema.TextMessagePart{State: schema.TextStateStreaming}})
		}
		a.message.Parts[a.textAt].Text.Text += event.Delta
	case "call":
		input, err := callInput(event)
		if err != nil {
			return err
		}
		a.message.Parts = append(a.message.Parts, schema.ConversationPart{Tool: &schema.ToolMessagePart{
			ToolCallID: event.ToolCallID, ToolName: event.ToolName, Input: input, Title: textOrNone(event.Title), State: schema.ToolCallStateInputAvailable,
		}})
	case "proposal":
		if tool := a.tool(event.ToolCallID); tool != nil {
			tool.State, tool.Approval = schema.ToolCallStateApprovalRequested, &schema.ToolApproval{ID: event.ApprovalID, Descriptor: event.Proposal}
		}
	case "answer":
		for _, part := range a.message.Parts {
			if tool := part.Tool; tool != nil && tool.Approval != nil && tool.Approval.ID == event.ApprovalID {
				tool.State, tool.Approval.Approved, tool.Approval.Reason = schema.ToolCallStateApprovalResponded, new(event.Approved), textOrNone(event.Reason)
			}
		}
	case "output":
		if tool := a.tool(event.ToolCallID); tool != nil {
			var output schema.ToolOutput
			if err := json.Unmarshal(event.Output, &output); err != nil {
				return err
			}
			tool.State, tool.Output = schema.ToolCallStateOutputAvailable, &output
		}
	case "failure":
		if tool := a.tool(event.ToolCallID); tool != nil {
			tool.State, tool.ErrorText = schema.ToolCallStateOutputError, new(event.ErrorText)
		}
	case "denied":
		if tool := a.tool(event.ToolCallID); tool != nil {
			tool.State = schema.ToolCallStateOutputDenied
		}
	}

	return nil
}

// tool is the part of the call id.
func (a *answer) tool(id string) *schema.ToolMessagePart {
	for _, part := range a.message.Parts {
		if part.Tool != nil && part.Tool.ToolCallID == id {
			return part.Tool
		}
	}

	return nil
}

func metadataOf(event runEvent) schema.ConversationMessageMetadata {
	if event.Metadata == nil {
		return schema.ConversationMessageMetadata{}
	}

	return *event.Metadata
}

func callInput(event runEvent) (map[string]jsontext.Value, error) {
	input := map[string]jsontext.Value{}
	if event.Input.Kind() != '{' {
		return input, nil
	}

	return input, json.Unmarshal(event.Input, &input)
}

func textOrNone(text string) *string {
	if text == "" {
		return nil
	}

	return &text
}
