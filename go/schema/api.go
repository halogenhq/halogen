package schema

import "encoding/json/jsontext"

// RecordPage is a page of a resource's records from the panel's HTTP API: Laravel's paginator,
// beside the page's groups and the summaries.
type RecordPage struct {
	// Groups is the groups of the page's records, on a page that the request groups.
	Groups []RecordGroup `json:"groups,omitzero"`
	// Page is the paginator's keys, which the list's pagination decides, with the records in `data`.
	Page map[string]jsontext.Value `json:",embed"`
	// Summaries is the summaries of the columns, when the request asks for them and the list sums
	// any up.
	Summaries *TableSummaries `json:"summaries,omitzero"`
}

// ActionRunResult is what an action of a resource did, or the detach of related records, from the
// panel's HTTP API.
type ActionRunResult struct {
	// Data is the data that the action answers with, or null without any.
	Data jsontext.Value `json:"data"`
	// Records is the outcome of each record that the request selected, or none for an action of the
	// resource as a whole.
	Records []RecordOutcome `json:"records"`
}

// PanelActionResult is what an action of the panel did, which runs on no resource, from the panel's
// HTTP API.
type PanelActionResult struct {
	// Data is the data that the action answers with, or null without any.
	Data jsontext.Value `json:"data"`
}

// AcceptedRun is the body of the 202 to an action that the queue runs, whose Location header holds
// the same URL.
type AcceptedRun struct {
	// Run is the URL of the run, which answers its [RunStatus].
	Run string `json:"run"`
}

// RunStatus is a queued run, which the URL of its 202 answers to the user who started it.
type RunStatus struct {
	// Action is the action's name.
	Action string `json:"action"`
	// ID is the run's ID.
	ID string `json:"id"`
	// Progress is how much of the run is done, in percent.
	Progress int `json:"progress"`
	// Records is the outcome of each record, once the run ended.
	Records []RecordOutcome `json:"records,omitzero"`
	// Status is where the run is.
	Status RunState `json:"status"`
}

// RunState is where a queued run is.
type RunState string

// The values of RunState.
const (
	// RunStateQueued is a run that the queue hasn't finished.
	RunStateQueued RunState = "queued"
	// RunStateFinished is a run that ended.
	RunStateFinished RunState = "finished"
	// RunStateCancelled is a run that was cancelled.
	RunStateCancelled RunState = "cancelled"
)
