package schema

// Conflict is a save that another user's save overtook: nothing was written, and the form merges
// the current values of the record, or of the page, field by field. A panel flashes it as `conflict`.
type Conflict struct {
	// Theirs is the current values of the fields that the form shows, by column.
	Theirs ResourceRecord `json:"theirs"`
	// Version is the current version, which the next save sends in `If-Match`.
	Version RecordVersion `json:"version"`
}

// UndoneCall is a call of the assistant whose run the user undid. A panel flashes it as `undone`.
type UndoneCall struct {
	// ConversationID is the conversation that the call belongs to.
	ConversationID string `json:"conversationId"`
	// ToolCallID is the call, as its message names it.
	ToolCallID string    `json:"toolCallId"`
	Undone     UndoneRun `json:"undone"`
}
