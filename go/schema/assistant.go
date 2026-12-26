package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
)

// AssistantPanel is the panel's assistant, as every page of a user who may open it shares it.
type AssistantPanel struct {
	// CanShareScreens is whether the user may share a screen with the team and pin it for them.
	CanShareScreens bool `json:"canShareScreens,omitzero"`
	// ConversationsURL is where the user's conversations answer, `{panel}/assistant/conversations`,
	// which the URL of each, of its messages and of its run extend.
	ConversationsURL string `json:"conversationsUrl"`
	// Description is the text under the heading of an empty conversation.
	Description *string `json:"description,omitzero"`
	// KeyBindings is the keyboard shortcuts that open the assistant, in one string, each apart by a
	// space, as UI SDK takes them: `mod+j`.
	KeyBindings *string `json:"keyBindings,omitzero"`
	// ScreensURL is the page that lists the saved screens, in a panel that keeps them.
	ScreensURL *string `json:"screensUrl,omitzero"`
	// Suggestions is the questions to start with, as the user would ask them.
	Suggestions []string `json:"suggestions,omitzero"`
}

// ConversationPage is a page of the user's conversations, the last one used first, `GET
// {panel}/assistant/conversations`.
type ConversationPage struct {
	// Data is the page's conversations.
	Data []Conversation `json:"data"`
	// NextCursor is what the query's `cursor` takes for the page after this one. Absent on the last.
	NextCursor *string `json:"nextCursor,omitzero"`
}

// Conversation is a conversation of the user, in one panel and tenant.
type Conversation struct {
	// ID is its ID, a ULID.
	ID string `json:"id"`
	// LastMessageAt is when its last message was written, in RFC 3339.
	LastMessageAt string `json:"lastMessageAt"`
	// Status is the run of its last answer, when it is `running` or `awaitingApproval`.
	Status MessageStatus `json:"status,omitzero"`
	// Title is the first message's words until the user renames it.
	Title string `json:"title"`
}

// MessageStatus is the state of an answer's run.
type MessageStatus string

// The values of MessageStatus.
const (
	// The model works on it.
	MessageStatusRunning MessageStatus = "running"
	// It waits for the user to answer its proposals.
	MessageStatusAwaitingApproval MessageStatus = "awaitingApproval"
	// It ended.
	MessageStatusCompleted MessageStatus = "completed"
	// The user stopped it. What it had written stays.
	MessageStatusStopped MessageStatus = "stopped"
	// The provider or the application failed.
	MessageStatusFailed MessageStatus = "failed"
	// Nothing wrote to it for 30 seconds, as when its server ended.
	MessageStatusInterrupted MessageStatus = "interrupted"
)

// ConversationMessages is a conversation with its messages, `GET
// {panel}/assistant/conversations/{id}`.
type ConversationMessages struct {
	// Conversation is the conversation.
	Conversation Conversation `json:"conversation"`
	// Messages is its messages, oldest first.
	Messages []ConversationMessage `json:"messages"`
}

// ConversationMessage is a message of a conversation, a `UIMessage` of the AI SDK.
type ConversationMessage struct {
	// ID is its ID, a ULID.
	ID string `json:"id"`
	// Metadata is what the panel says of the message beside its parts.
	Metadata ConversationMessageMetadata `json:"metadata"`
	// Parts is what it holds, in order.
	Parts []ConversationPart `json:"parts"`
	// Role is who wrote it.
	Role MessageRole `json:"role"`
}

// ConversationMessageMetadata is what the panel says of a message beside its parts.
type ConversationMessageMetadata struct {
	// ConversationID is the conversation that the message belongs to, which a first message has just
	// opened.
	ConversationID string `json:"conversationId"`
	// CreatedAt is when it was written, in RFC 3339.
	CreatedAt string `json:"createdAt"`
	// Shared is what the user shared with the message, as its chips name it.
	Shared []SharedContextLabel `json:"shared,omitzero"`
	// Status is where the run of an answer is. The user's own message has none.
	Status MessageStatus `json:"status,omitzero"`
}

// SharedContextLabel is what a message shared, as the conversation shows it.
type SharedContextLabel struct {
	// Label is its words, such as a record's title.
	Label string `json:"label"`
	// URL is where it leads, while it has a page that the user may open.
	URL *string `json:"url,omitzero"`
}

// ConversationPart is a part of a message, told apart by its `type`. It holds one of its fields.
type ConversationPart struct {
	Text      *TextMessagePart
	StepStart *StepStartMessagePart
	Tool      *ToolMessagePart
}

// MarshalJSONTo writes the one that it holds, with its "type".
func (c ConversationPart) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case c.Text != nil:
		return encodeTyped(enc, "text", c.Text)
	case c.StepStart != nil:
		return encodeTyped(enc, "step-start", c.StepStart)
	case c.Tool != nil:
		return encodeTyped(enc, "dynamic-tool", c.Tool)
	}

	return errors.New("schema: a ConversationPart holds nothing")
}

// UnmarshalJSONFrom reads one by its "type".
func (c *ConversationPart) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "type")
	if err != nil {
		return err
	}
	switch name {
	case "text":
		*c = ConversationPart{Text: new(TextMessagePart)}
		return decodeTagged(value, c.Text)
	case "step-start":
		*c = ConversationPart{StepStart: new(StepStartMessagePart)}
		return decodeTagged(value, c.StepStart)
	case "dynamic-tool":
		*c = ConversationPart{Tool: new(ToolMessagePart)}
		return decodeTagged(value, c.Tool)
	}

	return fmt.Errorf("schema: no ConversationPart has the type %q", name)
}

// TextMessagePart is a text of a message: the user's as they typed it, the assistant's as Markdown.
type TextMessagePart struct {
	// State is whether more of it may come.
	State TextState `json:"state,omitzero"`
	// Text is the text.
	Text string `json:"text"`
}

// TextState is whether more of a text may come.
type TextState string

// The values of TextState.
const (
	// It goes on.
	TextStateStreaming TextState = "streaming"
	// It is whole.
	TextStateDone TextState = "done"
)

// StepStartMessagePart is the start of a step of the run, one call of the model.
type StepStartMessagePart struct{}

// ToolMessagePart is a call of a tool, as the AI SDK's `dynamic-tool` part. `output`, `errorText`
// and `approval` follow its `state`.
type ToolMessagePart struct {
	// Approval is the proposal that the call waits or waited for.
	Approval *ToolApproval `json:"approval,omitzero"`
	// ErrorText is why the call did nothing.
	ErrorText *string `json:"errorText,omitzero"`
	// Input is the arguments that the model sent.
	Input map[string]jsontext.Value `json:"input"`
	// Output is what the user reads of the call's result. What the model read is `GET
	// {conversation}/calls/{call}`.
	Output *ToolOutput `json:"output,omitzero"`
	// State is where the call is.
	State ToolCallState `json:"state"`
	// Title is what the call does, in the user's words.
	Title *string `json:"title,omitzero"`
	// ToolCallID is the call's ID in the conversation.
	ToolCallID string `json:"toolCallId"`
	// ToolName is the tool's wire name, such as `list-records`.
	ToolName string `json:"toolName"`
}

// ToolApproval is a proposal and the user's answer to it.
type ToolApproval struct {
	// Approved is what the user answered. Absent while the call waits.
	Approved *bool `json:"approved,omitzero"`
	// Descriptor is what the user is asked to approve.
	Descriptor *Proposal `json:"descriptor,omitzero"`
	// ID is the ID that an approval names, a ULID.
	ID string `json:"id"`
	// Reason is what the user said as they declined.
	Reason *string `json:"reason,omitzero"`
}

// Proposal is a write that the assistant asks to make, in the panel's own words. Its records and
// values are frozen on the server.
type Proposal struct {
	// Changes is the fields that a save changes, with the value that each has and the one that it
	// takes.
	Changes []ActivityChange `json:"changes,omitzero"`
	// Count is how many records it writes, when there are more than `records` names.
	Count *int64 `json:"count,omitzero"`
	// Destructive is whether it destroys or unlinks what it writes, as a delete does.
	Destructive bool `json:"destructive,omitzero"`
	// ExpiresAt is when it lapses, in RFC 3339.
	ExpiresAt string `json:"expiresAt"`
	// IconNodes is the drawings of the icons that the fields of `changes` and `input` name. Absent
	// without one.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Input is the values that an action runs with, in its modal's order, under its fields'
	// labels. Absent for another write, and for an action without a modal.
	Input []ProposalInput `json:"input,omitzero"`
	// Label is what it does, such as `Publish`.
	Label string `json:"label"`
	// Records is the records that it writes, up to ten of them by title.
	Records []ProposalRecord `json:"records"`
	// Summary is what it writes in one line, such as `Approve 10 comments`, `Save “Rust 1.92 in
	// practice”` or `Create post`, which heads its card and stays in the conversation once the user
	// answers.
	Summary string `json:"summary"`
	// Undoable is whether the user can put back what it writes: by the Undo that its step offers, as
	// an undoable action's, or from the trash that a delete moves the records to, when the policy lets
	// them restore each. Absent for a create and a save.
	Undoable *bool `json:"undoable,omitzero"`
}

// ProposalInput is a value that an action runs with, as the model wrote it.
type ProposalInput struct {
	// Component is the modal's field, which formats the value as the modal would.
	Component *Component `json:"component,omitzero"`
	// Field is the field's name.
	Field string `json:"field"`
	// Label is the field's label.
	Label string `json:"label"`
	// Value is the value.
	Value jsontext.Value `json:"value"`
}

// ProposalRecord is a record that a proposal writes.
type ProposalRecord struct {
	// Description is the first line of what the list's card shows under its title, such as a
	// comment's first line, when the user sees that column.
	Description *string `json:"description,omitzero"`
	// Title is its title.
	Title string `json:"title"`
	// URL is its page, when it has one that the user may open.
	URL *string `json:"url,omitzero"`
}

// ToolOutput is what the user reads of a tool's result, by the tool: a screen for `show-screen`,
// suggestions for `suggest-edits`, and a summary for any other. It holds one of its fields.
type ToolOutput struct {
	Summary     *ToolSummary
	Screen      *ScreenOutput
	Suggestions *EditSuggestions
}

// MarshalJSONTo writes the one that it holds.
func (t ToolOutput) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case t.Summary != nil:
		return json.MarshalEncode(enc, t.Summary)
	case t.Screen != nil:
		return json.MarshalEncode(enc, t.Screen)
	case t.Suggestions != nil:
		return json.MarshalEncode(enc, t.Suggestions)
	}

	return errors.New("schema: a ToolOutput holds nothing")
}

// UnmarshalJSONFrom reads one by the key that only it has.
func (t *ToolOutput) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	value, err := dec.ReadValue()
	if err != nil {
		return err
	}
	var held map[string]jsontext.Value
	if err := json.Unmarshal(value, &held); err != nil {
		return err
	}
	switch {
	case held["summary"] != nil:
		*t = ToolOutput{Summary: new(ToolSummary)}
		return json.Unmarshal(value, t.Summary)
	case held["screen"] != nil:
		*t = ToolOutput{Screen: new(ScreenOutput)}
		return json.Unmarshal(value, t.Screen)
	case held["suggestions"] != nil:
		*t = ToolOutput{Suggestions: new(EditSuggestions)}
		return json.Unmarshal(value, t.Suggestions)
	}

	return errors.New("schema: a ToolOutput has a summary, a screen or suggestions")
}

// ToolSummary is a line on what a call did or read, with links to its records.
type ToolSummary struct {
	// Notification is the toast of the action that ran, which offers its Undo.
	Notification *Notification `json:"notification,omitzero"`
	// Records is the records that it read or wrote, up to ten.
	Records []ProposalRecord `json:"records,omitzero"`
	// Summary is the line, such as `Read 12 posts`.
	Summary string `json:"summary"`
	// Undo is which of the toast's actions undoes the run, and until when. A stored message has neither once the run
	// was undone or the time passed.
	Undo *ToolUndo `json:"undo,omitzero"`
	// Undone is what the user's undo of the run did, in a stored message. A stream leaves it out.
	Undone *UndoneRun `json:"undone,omitzero"`
}

// ToolUndo is the undo that a run offers.
type ToolUndo struct {
	// Action is the name of the action among the toast's.
	Action string `json:"action"`
	// ExpiresAt is when the undo ends, in RFC 3339. A client stops offering it then.
	ExpiresAt string `json:"expiresAt"`
}

// UndoneRun is what an undo did with the records of a run.
type UndoneRun struct {
	// Restored is the records that it put back.
	Restored int `json:"restored"`
	// Kept is the records that changed since the run, which keep their values.
	Kept int `json:"kept"`
	// Refused is the records that are gone, or that the user may no longer change.
	Refused int `json:"refused"`
}

// ScreenOutput is the screen that the assistant composed.
type ScreenOutput struct {
	// Screen is the screen. Each part's data loads from its own URL.
	Screen ScreenView `json:"screen"`
}

// EditSuggestions is the values that the assistant suggests for the form that the user shared,
// which a form of the same record takes while it shows.
type EditSuggestions struct {
	// Key is the record's route key. Absent for a form that creates one.
	Key *RecordKey `json:"key,omitzero"`
	// Resource is the form's resource's slug.
	Resource string `json:"resource"`
	// Suggestions is a value for each field.
	Suggestions []EditSuggestion `json:"suggestions"`
}

// EditSuggestion is a value suggested for a field, checked as the form's input.
type EditSuggestion struct {
	// Field is the field's name, or the path of an item's field, as `chapters.2.title`.
	Field string `json:"field"`
	// Label is the field's label.
	Label string `json:"label"`
	// Value is the value.
	Value jsontext.Value `json:"value"`
}

// ToolCallState is the state of a call of a tool.
type ToolCallState string

// The values of ToolCallState.
const (
	// It runs.
	ToolCallStateInputAvailable ToolCallState = "input-available"
	// It waits for the user.
	ToolCallStateApprovalRequested ToolCallState = "approval-requested"
	// The user answered, and it didn't run yet.
	ToolCallStateApprovalResponded ToolCallState = "approval-responded"
	// It ran.
	ToolCallStateOutputAvailable ToolCallState = "output-available"
	// It failed or was refused.
	ToolCallStateOutputError ToolCallState = "output-error"
	// The user declined it.
	ToolCallStateOutputDenied ToolCallState = "output-denied"
)

// MessageRole is the writer of a message.
type MessageRole string

// The values of MessageRole.
const (
	// The user.
	MessageRoleUser MessageRole = "user"
	// The assistant.
	MessageRoleAssistant MessageRole = "assistant"
)

// ToolCallRecord is what the provider received of a call, `GET {conversation}/calls/{call}`, which
// answers while the panel keeps it.
type ToolCallRecord struct {
	// Input is the arguments that the model sent.
	Input map[string]jsontext.Value `json:"input"`
	// Result is what the model read.
	Result jsontext.Value `json:"result"`
	// ToolName is the tool's wire name.
	ToolName string `json:"toolName"`
}

// ConversationMessageWrite is the JSON body of a message, `POST {panel}/assistant/conversations`,
// which opens a conversation, or `POST {conversation}/messages`. It answers with the stream.
type ConversationMessageWrite struct {
	// Context is what the user shares with it.
	Context []SharedContext `json:"context,omitzero"`
	// Text is the message.
	Text string `json:"text"`
}

// SharedContext is what a message shares, by reference. The server reads each again as the user. It
// holds one of its fields.
type SharedContext struct {
	Record    *SharedRecord
	List      *SharedList
	Selection *SharedSelection
	Form      *SharedForm
	Screen    *SharedScreen
}

// MarshalJSONTo writes the one that it holds, with its "type".
func (s SharedContext) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case s.Record != nil:
		return encodeTyped(enc, "record", s.Record)
	case s.List != nil:
		return encodeTyped(enc, "list", s.List)
	case s.Selection != nil:
		return encodeTyped(enc, "selection", s.Selection)
	case s.Form != nil:
		return encodeTyped(enc, "form", s.Form)
	case s.Screen != nil:
		return encodeTyped(enc, "screen", s.Screen)
	}

	return errors.New("schema: a SharedContext holds nothing")
}

// UnmarshalJSONFrom reads one by its "type".
func (s *SharedContext) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "type")
	if err != nil {
		return err
	}
	switch name {
	case "record":
		*s = SharedContext{Record: new(SharedRecord)}
		return decodeTagged(value, s.Record)
	case "list":
		*s = SharedContext{List: new(SharedList)}
		return decodeTagged(value, s.List)
	case "selection":
		*s = SharedContext{Selection: new(SharedSelection)}
		return decodeTagged(value, s.Selection)
	case "form":
		*s = SharedContext{Form: new(SharedForm)}
		return decodeTagged(value, s.Form)
	case "screen":
		*s = SharedContext{Screen: new(SharedScreen)}
		return decodeTagged(value, s.Screen)
	}

	return fmt.Errorf("schema: no SharedContext has the type %q", name)
}

// SharedRecord is a record's page.
type SharedRecord struct {
	// Key is the record's route key.
	Key RecordKey `json:"key"`
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
}

// SharedList is a list as it is filtered, searched and sorted.
type SharedList struct {
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// Query is the list's query string, without its `?`.
	Query string `json:"query"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
}

// SharedSelection is the records selected in a list.
type SharedSelection struct {
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// Query is the list's query string, without its `?`, which a selection of every record matches.
	Query *string `json:"query,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
	// Selection is the selection, as a bulk action sends it.
	Selection BulkSelection `json:"selection"`
}

// SharedForm is the form that the user is editing. Its values travel, since only the browser has
// them.
type SharedForm struct {
	// Key is the record's route key. Absent for a form that creates one.
	Key *RecordKey `json:"key,omitzero"`
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
	// Values is the fields' values by name, but secrets and files.
	Values map[string]jsontext.Value `json:"values"`
}

// SharedScreen is a saved screen.
type SharedScreen struct {
	// ID is the screen's ID.
	ID string `json:"id"`
}

// ConversationWrite is the JSON body that renames a conversation, `PATCH {conversation}`.
type ConversationWrite struct {
	// Title is its title.
	Title string `json:"title"`
}

// ApprovalsWrite is the JSON body that answers the proposals of a message, `POST
// {conversation}/approvals`. It names each one that waits, and answers with the stream.
type ApprovalsWrite struct {
	// Answers is an answer to each proposal.
	Answers []ApprovalAnswer `json:"answers"`
}

// ApprovalAnswer is the user's answer to a proposal.
type ApprovalAnswer struct {
	// Approved is whether it may run.
	Approved bool `json:"approved"`
	// ID is the proposal's ID.
	ID string `json:"id"`
	// Reason is what the model should know of a refusal.
	Reason *string `json:"reason,omitzero"`
}

// MessageChunk is an event of a run's stream, the JSON of a server-sent `data:` line, in the AI
// SDK's UI message stream protocol, version 1. It holds one of its fields.
type MessageChunk struct {
	Start                *StartChunk
	StartStep            *StartStepChunk
	TextStart            *TextStartChunk
	TextDelta            *TextDeltaChunk
	TextEnd              *TextEndChunk
	ToolInputAvailable   *ToolInputAvailableChunk
	ToolApprovalRequest  *ToolApprovalRequestChunk
	ToolApprovalResponse *ToolApprovalResponseChunk
	ToolOutputAvailable  *ToolOutputAvailableChunk
	ToolOutputError      *ToolOutputErrorChunk
	ToolOutputDenied     *ToolOutputDeniedChunk
	MessageMetadata      *MessageMetadataChunk
	FinishStep           *FinishStepChunk
	Wait                 *WaitChunk
	Error                *ErrorChunk
	Abort                *AbortChunk
	Finish               *FinishChunk
}

// MarshalJSONTo writes the one that it holds, with its "type".
func (m MessageChunk) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case m.Start != nil:
		return encodeTyped(enc, "start", m.Start)
	case m.StartStep != nil:
		return encodeTyped(enc, "start-step", m.StartStep)
	case m.TextStart != nil:
		return encodeTyped(enc, "text-start", m.TextStart)
	case m.TextDelta != nil:
		return encodeTyped(enc, "text-delta", m.TextDelta)
	case m.TextEnd != nil:
		return encodeTyped(enc, "text-end", m.TextEnd)
	case m.ToolInputAvailable != nil:
		return encodeTyped(enc, "tool-input-available", m.ToolInputAvailable)
	case m.ToolApprovalRequest != nil:
		return encodeTyped(enc, "tool-approval-request", m.ToolApprovalRequest)
	case m.ToolApprovalResponse != nil:
		return encodeTyped(enc, "tool-approval-response", m.ToolApprovalResponse)
	case m.ToolOutputAvailable != nil:
		return encodeTyped(enc, "tool-output-available", m.ToolOutputAvailable)
	case m.ToolOutputError != nil:
		return encodeTyped(enc, "tool-output-error", m.ToolOutputError)
	case m.ToolOutputDenied != nil:
		return encodeTyped(enc, "tool-output-denied", m.ToolOutputDenied)
	case m.MessageMetadata != nil:
		return encodeTyped(enc, "message-metadata", m.MessageMetadata)
	case m.FinishStep != nil:
		return encodeTyped(enc, "finish-step", m.FinishStep)
	case m.Wait != nil:
		return encodeTyped(enc, "data-wait", m.Wait)
	case m.Error != nil:
		return encodeTyped(enc, "error", m.Error)
	case m.Abort != nil:
		return encodeTyped(enc, "abort", m.Abort)
	case m.Finish != nil:
		return encodeTyped(enc, "finish", m.Finish)
	}

	return errors.New("schema: a MessageChunk holds nothing")
}

// UnmarshalJSONFrom reads one by its "type".
func (m *MessageChunk) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "type")
	if err != nil {
		return err
	}
	switch name {
	case "start":
		*m = MessageChunk{Start: new(StartChunk)}
		return decodeTagged(value, m.Start)
	case "start-step":
		*m = MessageChunk{StartStep: new(StartStepChunk)}
		return decodeTagged(value, m.StartStep)
	case "text-start":
		*m = MessageChunk{TextStart: new(TextStartChunk)}
		return decodeTagged(value, m.TextStart)
	case "text-delta":
		*m = MessageChunk{TextDelta: new(TextDeltaChunk)}
		return decodeTagged(value, m.TextDelta)
	case "text-end":
		*m = MessageChunk{TextEnd: new(TextEndChunk)}
		return decodeTagged(value, m.TextEnd)
	case "tool-input-available":
		*m = MessageChunk{ToolInputAvailable: new(ToolInputAvailableChunk)}
		return decodeTagged(value, m.ToolInputAvailable)
	case "tool-approval-request":
		*m = MessageChunk{ToolApprovalRequest: new(ToolApprovalRequestChunk)}
		return decodeTagged(value, m.ToolApprovalRequest)
	case "tool-approval-response":
		*m = MessageChunk{ToolApprovalResponse: new(ToolApprovalResponseChunk)}
		return decodeTagged(value, m.ToolApprovalResponse)
	case "tool-output-available":
		*m = MessageChunk{ToolOutputAvailable: new(ToolOutputAvailableChunk)}
		return decodeTagged(value, m.ToolOutputAvailable)
	case "tool-output-error":
		*m = MessageChunk{ToolOutputError: new(ToolOutputErrorChunk)}
		return decodeTagged(value, m.ToolOutputError)
	case "tool-output-denied":
		*m = MessageChunk{ToolOutputDenied: new(ToolOutputDeniedChunk)}
		return decodeTagged(value, m.ToolOutputDenied)
	case "message-metadata":
		*m = MessageChunk{MessageMetadata: new(MessageMetadataChunk)}
		return decodeTagged(value, m.MessageMetadata)
	case "finish-step":
		*m = MessageChunk{FinishStep: new(FinishStepChunk)}
		return decodeTagged(value, m.FinishStep)
	case "data-wait":
		*m = MessageChunk{Wait: new(WaitChunk)}
		return decodeTagged(value, m.Wait)
	case "error":
		*m = MessageChunk{Error: new(ErrorChunk)}
		return decodeTagged(value, m.Error)
	case "abort":
		*m = MessageChunk{Abort: new(AbortChunk)}
		return decodeTagged(value, m.Abort)
	case "finish":
		*m = MessageChunk{Finish: new(FinishChunk)}
		return decodeTagged(value, m.Finish)
	}

	return fmt.Errorf("schema: no MessageChunk has the type %q", name)
}

// StartChunk is the start of a message, which a reader that follows a run gets first too.
type StartChunk struct {
	// MessageID is the answer's ID.
	MessageID string `json:"messageId"`
	// MessageMetadata is what the panel says of the answer.
	MessageMetadata ConversationMessageMetadata `json:"messageMetadata"`
}

// StartStepChunk is the start of a step, one call of the model.
type StartStepChunk struct{}

// TextStartChunk is the start of a text.
type TextStartChunk struct {
	// ID is the text's ID in the message.
	ID string `json:"id"`
}

// TextDeltaChunk is what comes next in a text.
type TextDeltaChunk struct {
	// Delta is what comes next.
	Delta string `json:"delta"`
	// ID is the text's ID.
	ID string `json:"id"`
}

// TextEndChunk is the end of a text.
type TextEndChunk struct {
	// ID is the text's ID.
	ID string `json:"id"`
}

// ToolInputAvailableChunk is a call of a tool, as the model makes it.
type ToolInputAvailableChunk struct {
	// Dynamic is the browser has no type for the tool.
	Dynamic bool `json:"dynamic"`
	// Input is the arguments that the model sent.
	Input map[string]jsontext.Value `json:"input"`
	// Title is what the call does, in the user's words.
	Title *string `json:"title,omitzero"`
	// ToolCallID is the call's ID.
	ToolCallID string `json:"toolCallId"`
	// ToolName is the tool's wire name.
	ToolName string `json:"toolName"`
}

// ToolApprovalRequestChunk is a call that waits for the user.
type ToolApprovalRequestChunk struct {
	// ApprovalDescriptor is what the user is asked to approve.
	ApprovalDescriptor Proposal `json:"approvalDescriptor"`
	// ApprovalID is the proposal's ID.
	ApprovalID string `json:"approvalId"`
	// ToolCallID is the call's ID.
	ToolCallID string `json:"toolCallId"`
}

// ToolApprovalResponseChunk is the user's answer to a call that waited, which a replay of the
// message holds too.
type ToolApprovalResponseChunk struct {
	// ApprovalID is the proposal's ID.
	ApprovalID string `json:"approvalId"`
	// Approved is whether it may run.
	Approved bool `json:"approved"`
	// Reason is what the user said as they declined.
	Reason *string `json:"reason,omitzero"`
}

// ToolOutputAvailableChunk is the end of a call.
type ToolOutputAvailableChunk struct {
	// Output is what the user reads of its result.
	Output ToolOutput `json:"output"`
	// ToolCallID is the call's ID.
	ToolCallID string `json:"toolCallId"`
}

// ToolOutputErrorChunk is a call that failed or was refused.
type ToolOutputErrorChunk struct {
	// ErrorText is why it did nothing.
	ErrorText string `json:"errorText"`
	// ToolCallID is the call's ID.
	ToolCallID string `json:"toolCallId"`
}

// ToolOutputDeniedChunk is a call that the user declined.
type ToolOutputDeniedChunk struct {
	// ToolCallID is the call's ID.
	ToolCallID string `json:"toolCallId"`
}

// MessageMetadataChunk is a change of what the panel says of the answer, such as its status.
type MessageMetadataChunk struct {
	// MessageMetadata is all of it.
	MessageMetadata ConversationMessageMetadata `json:"messageMetadata"`
}

// FinishStepChunk is the end of a step.
type FinishStepChunk struct{}

// WaitChunk is the provider's ask that the run wait before it asks again, as
// on a rate limit or an overload, in the protocol's transient data part,
// which no message keeps.
type WaitChunk struct {
	// Data is how long the run waits.
	Data Wait `json:"data"`
	// Transient is that no message keeps it.
	Transient bool `json:"transient"`
}

// Wait is how long the run waits before it asks the provider again.
type Wait struct {
	// Seconds is how long, in seconds.
	Seconds int64 `json:"seconds"`
}

// ErrorChunk is a failure of the run. `finish` follows.
type ErrorChunk struct {
	// ErrorText is what the user reads.
	ErrorText string `json:"errorText"`
}

// AbortChunk is the user's stop of the run.
type AbortChunk struct {
	// Reason is why it stopped.
	Reason *string `json:"reason,omitzero"`
}

// FinishChunk is the end of the message. `data: [DONE]` follows.
type FinishChunk struct {
	// MessageMetadata is what the panel says of the answer.
	MessageMetadata ConversationMessageMetadata `json:"messageMetadata"`
}
