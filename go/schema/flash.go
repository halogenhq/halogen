package schema

// Conflict is a save that another user's save overtook: nothing was written, and the form merges
// the current values of the record, or of the page, field by field. A panel flashes it as `conflict`.
type Conflict struct {
	// Theirs is the current values of the fields that the form shows, by column.
	Theirs ResourceRecord `json:"theirs"`
	// Version is the current version, which the next save sends back.
	Version RecordVersion `json:"version"`
}
