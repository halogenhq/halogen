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

// RevealedValues is the values that an action's run shows once, such as a key that it just made.
// Nothing keeps them: no notification, log or answer to a program has them, and neither does the next
// page. A panel flashes them as `revealedValues`.
type RevealedValues struct {
	// Title is the dialog's title.
	Title string `json:"title"`
	// Description is the sentence under the title, in place of the one that asks the user to copy the
	// values now.
	Description *string `json:"description,omitzero"`
	// Values is the values, in order.
	Values []RevealedValue `json:"values"`
}

// RevealedValue is a value that an action's run reveals, beside a button that copies it.
type RevealedValue struct {
	// Label is what the value is, such as "API key".
	Label string `json:"label"`
	Value string `json:"value"`
}
