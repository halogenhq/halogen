package schema

// Conflict is a save that another user's save overtook: nothing was written, and the form merges
// the record's current values, field by field. A panel flashes it as `conflict`.
type Conflict struct {
	// Theirs is the record's current values of the fields the form shows, by column.
	Theirs ResourceRecord `json:"theirs"`
	// Version is the record's current version, which the next save sends back.
	Version RecordVersion `json:"version"`
}
