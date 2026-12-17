package operations

import (
	"context"
	"slices"
	"time"

	"go.laravel.com/workflow"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The store gives its newest runs, up to a limit and from no cursor, so each
// page reads the ones before it.
const mostRuns = 500

// RunStatus is how far a run has come.
type RunStatus string

// The statuses of a run.
const (
	RunStatusPending   RunStatus = "pending"
	RunStatusRunning   RunStatus = "running"
	RunStatusWaiting   RunStatus = "waiting"
	RunStatusCompleted RunStatus = "completed"
	RunStatusFailed    RunStatus = "failed"
	RunStatusCancelled RunStatus = "cancelled"
)

var runStatusLabels = map[RunStatus]string{
	RunStatusPending: "Pending", RunStatusRunning: "Running", RunStatusWaiting: "Waiting",
	RunStatusCompleted: "Completed", RunStatusFailed: "Failed", RunStatusCancelled: "Cancelled",
}

// Label returns the status's name.
func (s RunStatus) Label() string { return runStatusLabels[s] }

var (
	runStatuses     = []RunStatus{RunStatusPending, RunStatusRunning, RunStatusWaiting, RunStatusCompleted, RunStatusFailed, RunStatusCancelled}
	runStatusColors = []schema.ValueColor{
		table.ValueColor(RunStatusPending, schema.ColorGray),
		table.ValueColor(RunStatusRunning, schema.ColorInfo),
		table.ValueColor(RunStatusWaiting, schema.ColorWarning),
		table.ValueColor(RunStatusCompleted, schema.ColorSuccess),
		table.ValueColor(RunStatusFailed, schema.ColorDanger),
		table.ValueColor(RunStatusCancelled, schema.ColorGray),
	}
)

func runStatusValues() []schema.ValueLabel {
	labels := make([]schema.ValueLabel, len(runStatuses))
	for i, status := range runStatuses {
		labels[i] = table.ValueLabel(status, status.Label())
	}

	return labels
}

// Step is a step, a sleep or a wait of a run, without what it returned.
type Step struct {
	Name   string  `json:"name"`
	Status string  `json:"status"`
	Tries  int     `json:"tries"`
	Error  *string `json:"error"`
}

// WorkflowRun is a run of a workflow. Its input and its output stay out,
// since they may hold a customer's data.
type WorkflowRun struct {
	ID         string            `json:"id"`
	Workflow   string            `json:"workflow"`
	Status     RunStatus         `json:"status"`
	CreatedAt  time.Time         `json:"created_at"`
	FinishedAt *time.Time        `json:"finished_at"`
	WakeAt     *time.Time        `json:"wake_at"`
	Attributes map[string]string `json:"attributes"`
	// Error is the error that the run failed with, or why it was cancelled,
	// on its own page alone, as Steps are.
	Error *string `json:"error"`
	Steps []Step  `json:"steps"`
}

// "Try again" of a panel's import checks whose it is and that its file is
// kept, which a retry here wouldn't.
func (r *WorkflowRun) isImport() bool {
	return !slices.ContainsFunc([]string{"import", "rows", "list"}, func(attribute string) bool {
		_, has := r.Attributes[attribute]

		return !has
	})
}

func (r *WorkflowRun) goesOn() bool {
	return r.Status == RunStatusPending || r.Status == RunStatusRunning || r.Status == RunStatusWaiting
}

func summarized(run workflow.RunSummary) WorkflowRun {
	return WorkflowRun{
		ID: string(run.ID), Workflow: run.Workflow, Status: RunStatus(run.Status), CreatedAt: run.CreatedAt,
		FinishedAt: timeOf(run.FinishedAt), WakeAt: timeOf(run.WakeAt), Attributes: run.Attributes,
	}
}

func detailed(run workflow.RunInfo) WorkflowRun {
	found := WorkflowRun{
		ID: string(run.ID), Workflow: run.Workflow, Status: RunStatus(run.Status), CreatedAt: run.CreatedAt,
		FinishedAt: timeOf(run.FinishedAt), WakeAt: timeOf(run.WakeAt), Attributes: run.Attributes,
		Error: textOf(run.Error), Steps: make([]Step, len(run.Steps)),
	}
	for i, step := range run.Steps {
		found.Steps[i] = Step{Name: step.Name, Status: string(step.Status), Tries: step.Tries, Error: textOf(step.Error)}
	}

	return found
}

func timeOf(at time.Time) *time.Time {
	if at.IsZero() {
		return nil
	}

	return &at
}

func textOf(text string) *string {
	if text == "" {
		return nil
	}

	return &text
}

// WorkflowRuns lists and reads the newest runs of the application's
// workflows.
type WorkflowRuns[U User] struct{}

// Capabilities returns the column that the list sorts by and its filter.
func (WorkflowRuns[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id"}, Filterable: []string{"status"}}
}

// Records returns the page of runs that query asks for.
func (WorkflowRuns[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[WorkflowRun], error) {
	var page halogen.SourcePage[WorkflowRun]
	oldestFirst := len(query.Sort) > 0 && !query.Sort[0].Descending
	filter := workflow.Filter{Status: workflow.Status(query.Filters["status"].Value), Limit: mostRuns}
	if !oldestFirst {
		filter.Limit = min(query.Offset()+query.PerPage, mostRuns)
	}
	runs, err := workflow.Runs(ctx, filter)
	if err != nil {
		return page, err
	}
	if oldestFirst {
		slices.Reverse(runs)
	}
	first := min(query.Offset(), len(runs))
	for _, run := range runs[first:min(first+query.PerPage, len(runs))] {
		page.Rows = append(page.Rows, summarized(run))
	}

	return page, nil
}

// Find returns the run whose ID is key with its steps, or nil.
func (WorkflowRuns[U]) Find(ctx context.Context, key string, _ *U) (*WorkflowRun, error) {
	run, ok, err := workflow.Find(ctx, workflow.RunID(key))
	if err != nil || !ok {
		return nil, err
	}

	return new(detailed(run)), nil
}

// RetryRun goes on with a failed run from the step that failed.
type RetryRun[U User] struct{}

// Definition labels the action.
func (RetryRun[U]) Definition(d *action.Definition[WorkflowRun, struct{}]) *action.Definition[WorkflowRun, struct{}] {
	return d.Label("Retry").
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("The run goes on from the step that failed, whose work runs again.").
		VisibleFunc(func(r *WorkflowRun) bool { return r.Status == RunStatusFailed && !r.isImport() })
}

// Authorize lets the users who change the queued work retry the run.
func (RetryRun[U]) Authorize(ctx context.Context, user *U, _ *WorkflowRun) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the run again.
func (RetryRun[U]) Handle(ctx context.Context, run *WorkflowRun, _ *U, _ struct{}) (*action.Result, error) {
	retried, err := workflow.Retry(ctx, workflow.RunID(run.ID))
	if err != nil {
		return nil, err
	}
	if !retried {
		return action.Danger("The run can't be retried: it went on, or its data is deleted."), nil
	}
	run.Status = RunStatusPending

	return action.Success("The run goes on."), nil
}

// CancelRun stops a run that hasn't ended.
type CancelRun[U User] struct{}

// Definition labels the action.
func (CancelRun[U]) Definition(d *action.Definition[WorkflowRun, struct{}]) *action.Definition[WorkflowRun, struct{}] {
	return d.Label("Cancel").
		Icon(schema.IconBan).
		Color(schema.ColorDanger).
		Destructive().
		RequiresConfirmation().
		ModalDescription("A step that is running finishes, and nothing starts after it.").
		VisibleFunc(func(r *WorkflowRun) bool { return r.goesOn() && !r.isImport() })
}

// Authorize lets the users who change the queued work cancel the run.
func (CancelRun[U]) Authorize(ctx context.Context, user *U, _ *WorkflowRun) error {
	return Manage[U]()(ctx, user)
}

// Handle cancels the run.
func (CancelRun[U]) Handle(ctx context.Context, run *WorkflowRun, _ *U, _ struct{}) (*action.Result, error) {
	cancelled, err := workflow.Cancel(ctx, workflow.RunID(run.ID), "")
	if err != nil {
		return nil, err
	}
	if !cancelled {
		return action.Danger("The run has ended already."), nil
	}
	run.Status = RunStatusCancelled

	return action.Success("The run is cancelled."), nil
}

func workflowRunsResource[U User]() *halogen.StoreResource[WorkflowRun, U] {
	retry := func() *action.RecordAction[WorkflowRun, U, struct{}] { return action.NewRecordAction(RetryRun[U]{}) }
	cancel := func() *action.RecordAction[WorkflowRun, U, struct{}] { return action.NewRecordAction(CancelRun[U]{}) }

	return halogen.NewStoreResource(WorkflowRuns[U]{}, func(r *WorkflowRun) *string { return &r.ID }).
		Policy(policy[WorkflowRun, U]()).
		NavigationLabel("Workflows").
		NavigationIcon(schema.IconWorkflow).
		NavigationSort(4).
		RecordTitleAttribute(func(r *WorkflowRun) *string { return &r.Workflow }).
		WithoutCreatePage().
		WithoutEditPage().
		Form(func(*WorkflowRun) *form.Form { return form.New() }).
		Table(func(r *WorkflowRun) *table.Table {
			return table.New(
				table.NewTextColumn(&r.Workflow),
				table.NewTextColumn(&r.Status).Badge().Labels(runStatusValues()...).Colors(runStatusColors...),
				table.NewTextColumn(&r.CreatedAt).Label("Started").Since(),
				table.NewTextColumn(&r.FinishedAt).Label("Ended").Since().Placeholder("Not yet"),
			).
				Description("The newest 500 runs. `workflow:list` shows the older ones.").
				Filters(table.NewSelectFilter(&r.Status).EnumOptions(runStatuses...)).
				DefaultSort(&r.ID, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading("No workflow runs").
				EmptyStateIcon(schema.IconWorkflow).
				Paginated(25, 50, 100)
		}).
		Infolist(func(r *WorkflowRun) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&r.Workflow),
				entries.NewTextEntry(&r.Status).Badge().Labels(runStatusValues()...).Colors(runStatusColors...),
				entries.NewTextEntry(&r.CreatedAt).Label("Started").DateTime(),
				entries.NewTextEntry(&r.FinishedAt).Label("Ended").DateTime().Placeholder("Not yet"),
				entries.NewTextEntry(&r.WakeAt).Label("Wakes").DateTime().Placeholder("Nothing scheduled"),
				entries.NewKeyValueEntry(&r.Attributes),
				entries.NewTextEntry(&r.Error).ColumnSpanFull().Placeholder("No error"),
				entries.NewRepeatableEntry(&r.Steps).
					ColumnSpanFull().
					Table(entries.NewTableColumn("Step"), entries.NewTableColumn("Status"), entries.NewTableColumn("Tries"), entries.NewTableColumn("Error")).
					Schema(func(s *Step) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&s.Name),
							entries.NewTextEntry(&s.Status),
							entries.NewTextEntry(&s.Tries),
							entries.NewTextEntry(&s.Error).Placeholder("None"),
						}
					}),
			)
		}).
		RecordActions(action.NewViewAction(), retry(), cancel()).
		ToolbarActions().
		ViewHeaderActions(retry(), cancel())
}
