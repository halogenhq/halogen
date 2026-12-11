package schema

// Conflict is a save that another user's save overtook: nothing was written, and the form merges
// the record's current values, field by field. A panel flashes it as `conflict`.
type Conflict struct {
	// Theirs is the record's current values of the fields the form shows, by column.
	Theirs ResourceRecord `json:"theirs"`
	// Version is the record's current version, which the next save sends back.
	Version RecordVersion `json:"version"`
}

// BulkOutcome is how a bulk action's run went on each selected record, which a panel flashes as
// `bulkOutcome`, each selected route key once, in the order of the selection.
type BulkOutcome struct {
	// Records is the outcome of each selected record.
	Records []RecordOutcome `json:"records"`
}

// RecordOutcome is how a bulk action's run went on one selected record.
type RecordOutcome struct {
	// Key is the record's route key, as the selection sent it.
	Key string `json:"key"`
	// Outcome is what the run did with the record.
	Outcome Outcome `json:"outcome"`
	// Reason is why the run rejected the record, failed on it or didn't attempt it, when it says.
	Reason *string `json:"reason,omitzero"`
	// Title is the record's title, when the run found the record.
	Title *string `json:"title,omitzero"`
}

// Outcome is what a bulk action's run did with one selected record.
type Outcome string

// The outcomes of a bulk action's run on a record.
const (
	// OutcomeSucceeded is a run on the record whose writes stay.
	OutcomeSucceeded Outcome = "succeeded"
	// OutcomeRejected is a record that the run didn't run on: out of the user's reach, refused by
	// the action, changed since the user selected it, or skipped.
	OutcomeRejected Outcome = "rejected"
	// OutcomeFailed is a run that failed on the record, whose writes rolled back.
	OutcomeFailed Outcome = "failed"
	// OutcomeNotAttempted is a record that the run stopped before.
	OutcomeNotAttempted Outcome = "notAttempted"
)
