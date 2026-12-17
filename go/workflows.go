package operations

import (
	"context"
	"net/http"
	"slices"
	"time"

	"go.laravel.com/web"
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

var runStatusTexts = map[RunStatus]text{
	RunStatusPending: textRunsPending, RunStatusRunning: textRunsRunning, RunStatusWaiting: textRunsWaiting,
	RunStatusCompleted: textRunsCompleted, RunStatusFailed: textRunsFailed, RunStatusCancelled: textRunsCancelled,
}

// Label returns the status's name.
func (s RunStatus) Label() string { return word(runStatusTexts[s]) }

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

func runStatusOf(status workflow.Status) RunStatus {
	if _, known := runStatusTexts[RunStatus(status)]; known {
		return RunStatus(status)
	}

	// A status that the framework adds is one of a run that goes on, whose
	// cancel checks it again.
	return RunStatusRunning
}

func runStatusLabels() []schema.ValueLabel {
	labels := make([]schema.ValueLabel, len(runStatuses))
	for i, status := range runStatuses {
		labels[i] = table.ValueLabel(status, status.Label())
	}

	return labels
}

// StepStatus is how far a step, a sleep or a wait has come: Pending while a
// step runs or will be tried again, a sleep hasn't ended or nothing resumed
// a wait, and Failed once a step is out of tries.
type StepStatus string

// The statuses of a step.
const (
	StepStatusPending   StepStatus = "pending"
	StepStatusCompleted StepStatus = "completed"
	StepStatusFailed    StepStatus = "failed"
)

func stepStatusOf(status workflow.Status) StepStatus {
	switch status {
	case workflow.Completed:
		return StepStatusCompleted
	case workflow.Failed:
		return StepStatusFailed
	default:
		return StepStatusPending
	}
}

func stepStatusLabels() []schema.ValueLabel {
	return []schema.ValueLabel{
		table.ValueLabel(StepStatusPending, word(textRunsPending)),
		table.ValueLabel(StepStatusCompleted, word(textRunsCompleted)),
		table.ValueLabel(StepStatusFailed, word(textRunsFailed)),
	}
}

var stepStatusColors = []schema.ValueColor{
	table.ValueColor(StepStatusPending, schema.ColorGray),
	table.ValueColor(StepStatusCompleted, schema.ColorSuccess),
	table.ValueColor(StepStatusFailed, schema.ColorDanger),
}

// Step is a step, a sleep or a wait of a run, without what it returned.
type Step struct {
	Name   string     `json:"name"`
	Status StepStatus `json:"status"`
	Tries  int        `json:"tries"`
	Error  *string    `json:"error"`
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
	// IsImport reports whether it is a panel's import, which only its owner
	// resumes.
	IsImport bool `json:"is_import"`
	// Error is the error that the run failed with, or why it was cancelled,
	// on its own page alone, as Steps are.
	Error *string `json:"error"`
	Steps []Step  `json:"steps"`
}

// "Try again" of a panel's import checks whose it is and that its file is
// kept, which a retry here wouldn't.
func isImport(attributes map[string]string) bool {
	return !slices.ContainsFunc([]string{"import", "rows", "list"}, func(attribute string) bool {
		_, has := attributes[attribute]

		return !has
	})
}

func (r *WorkflowRun) goesOn() bool {
	return r.Status == RunStatusPending || r.Status == RunStatusRunning || r.Status == RunStatusWaiting
}

func summarized(run workflow.RunSummary) WorkflowRun {
	return WorkflowRun{
		ID: string(run.ID), Workflow: run.Workflow, Status: runStatusOf(run.Status), CreatedAt: run.CreatedAt,
		FinishedAt: timeOf(run.FinishedAt), WakeAt: timeOf(run.WakeAt), Attributes: run.Attributes,
		IsImport: isImport(run.Attributes),
	}
}

func detailed(run workflow.RunInfo) WorkflowRun {
	found := WorkflowRun{
		ID: string(run.ID), Workflow: run.Workflow, Status: runStatusOf(run.Status), CreatedAt: run.CreatedAt,
		FinishedAt: timeOf(run.FinishedAt), WakeAt: timeOf(run.WakeAt), Attributes: run.Attributes,
		IsImport: isImport(run.Attributes), Error: textOf(run.Error), Steps: make([]Step, len(run.Steps)),
	}
	for i, step := range run.Steps {
		found.Steps[i] = Step{Name: step.Name, Status: stepStatusOf(step.Status), Tries: step.Tries, Error: textOf(step.Error)}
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

// Records returns the page of runs that query asks for. A page reads one run
// more than it shows, so that a full page knows whether another follows it.
func (WorkflowRuns[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[WorkflowRun], error) {
	var page halogen.SourcePage[WorkflowRun]
	filter := workflow.Filter{Limit: mostRuns}
	if named := query.Filters["status"].Value; named != "" {
		status, err := workflow.ParseStatus(named)
		if err != nil {
			return page, web.Errorf(http.StatusUnprocessableEntity, "%s", err)
		}
		filter.Status = status
	}
	oldestFirst := len(query.Sort) > 0 && !query.Sort[0].Descending
	if !oldestFirst {
		filter.Limit = min(query.Offset()+query.PerPage+1, mostRuns)
	}
	runs, err := workflow.Runs(ctx, filter)
	if err != nil {
		return page, err
	}
	if len(runs) < filter.Limit || filter.Limit == mostRuns {
		page.Total = new(len(runs))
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

// Exists reports whether a run's ID is key. Whoever may list the runs finds
// every one, so one that Find doesn't give is pruned.
func (WorkflowRuns[U]) Exists(ctx context.Context, key string) (bool, error) {
	_, ok, err := workflow.Find(ctx, workflow.RunID(key))

	return ok, err
}

// RetryRun goes on with a failed run from the step that failed.
type RetryRun[U User] struct{}

// Definition labels the action.
func (RetryRun[U]) Definition(d *action.Definition[WorkflowRun, struct{}]) *action.Definition[WorkflowRun, struct{}] {
	return d.Label(catalog.Label(textActionsRetry)).
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription(catalog.Label(textRunsRetryDescription)).
		VisibleFunc(func(r *WorkflowRun) bool { return r.Status == RunStatusFailed && !r.IsImport })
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
		return action.Danger(catalog.Message(ctx, textRunsRetryRefused)), nil
	}
	run.Status = RunStatusPending

	return action.Success(catalog.Message(ctx, textRunsRetryDone)), nil
}

// CancelRun stops a run that hasn't ended.
type CancelRun[U User] struct{}

// Definition labels the action.
func (CancelRun[U]) Definition(d *action.Definition[WorkflowRun, struct{}]) *action.Definition[WorkflowRun, struct{}] {
	return d.Label(catalog.Label(textActionsCancel)).
		Icon(schema.IconBan).
		Color(schema.ColorDanger).
		Destructive().
		RequiresConfirmation().
		ModalDescription(catalog.Label(textRunsCancelDescription)).
		VisibleFunc(func(r *WorkflowRun) bool { return r.goesOn() && !r.IsImport })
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
		return action.Danger(catalog.Message(ctx, textRunsCancelRefused)), nil
	}
	run.Status = RunStatusCancelled

	return action.Success(catalog.Message(ctx, textRunsCancelDone)), nil
}

func workflowRunsResource[U User]() *halogen.StoreResource[WorkflowRun, U] {
	retry := func() *action.RecordAction[WorkflowRun, U, struct{}] { return action.NewRecordAction(RetryRun[U]{}) }
	cancel := func() *action.RecordAction[WorkflowRun, U, struct{}] { return action.NewRecordAction(CancelRun[U]{}) }

	return halogen.NewStoreResource(WorkflowRuns[U]{}, func(r *WorkflowRun) *string { return &r.ID }).
		Policy(policy[WorkflowRun, U]()).
		ModelLabel(catalog.Label(textRunsModel)).
		PluralModelLabel(catalog.Label(textRunsModels)).
		NavigationLabel(catalog.Label(textRunsNavigation)).
		NavigationIcon(schema.IconWorkflow).
		NavigationSort(4).
		RecordTitleAttribute(func(r *WorkflowRun) *string { return &r.Workflow }).
		WithoutCreatePage().
		WithoutEditPage().
		Form(func(*WorkflowRun) *form.Form { return form.New() }).
		Table(func(r *WorkflowRun) *table.Table {
			return table.New(
				table.NewTextColumn(&r.Workflow).Label(catalog.Label(textRunsWorkflow)),
				table.NewTextColumn(&r.Status).Label(catalog.Label(textRunsStatus)).Badge().
					Labels(runStatusLabels()...).Colors(runStatusColors...),
				table.NewTextColumn(&r.CreatedAt).Label(catalog.Label(textRunsStarted)).Since().DateTimeTooltip(),
				table.NewTextColumn(&r.FinishedAt).Label(catalog.Label(textRunsEnded)).Since().DateTimeTooltip().
					Placeholder(catalog.Label(textPlaceholdersNotYet)),
			).
				Description(catalog.Label(textRunsDescription)).
				Filters(table.NewSelectFilter(&r.Status).Label(catalog.Label(textRunsStatus)).EnumOptions(runStatuses...)).
				DefaultSort(&r.ID, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading(catalog.Label(textRunsEmptyHeading)).
				EmptyStateIcon(schema.IconWorkflow).
				Paginated(25, 50, 100)
		}).
		Infolist(func(r *WorkflowRun) *entries.Infolist {
			return entries.New(
				entries.NewComputedTextEntry("resumed_by", func(ctx context.Context, _ *WorkflowRun) string {
					return catalog.Message(ctx, textRunsImportDescription)
				}).
					Label(catalog.Label(textRunsImportHeading)).
					Icon(schema.IconInfo).
					ColumnSpanFull().
					VisibleFunc(func(r *WorkflowRun) bool { return r.IsImport }),
				entries.NewTextEntry(&r.Workflow).Label(catalog.Label(textRunsWorkflow)),
				entries.NewTextEntry(&r.Status).Label(catalog.Label(textRunsStatus)).Badge().
					Labels(runStatusLabels()...).Colors(runStatusColors...),
				entries.NewTextEntry(&r.CreatedAt).Label(catalog.Label(textRunsStarted)).DateTime(),
				entries.NewTextEntry(&r.FinishedAt).Label(catalog.Label(textRunsEnded)).DateTime().
					Placeholder(catalog.Label(textPlaceholdersNotYet)),
				entries.NewTextEntry(&r.WakeAt).Label(catalog.Label(textRunsWakes)).DateTime().
					Placeholder(catalog.Label(textRunsNothingScheduled)),
				entries.NewKeyValueEntry(&r.Attributes).Label(catalog.Label(textRunsAttributes)),
				entries.NewTextEntry(&r.Error).Label(catalog.Label(textRunsError)).ColumnSpanFull().
					Placeholder(catalog.Label(textRunsNoError)),
				entries.NewRepeatableEntry(&r.Steps).
					Label(catalog.Label(textRunsSteps)).
					ColumnSpanFull().
					Table(
						entries.NewTableColumn(catalog.Label(textRunsStep)),
						entries.NewTableColumn(catalog.Label(textRunsStatus)),
						entries.NewTableColumn(catalog.Label(textRunsTries)),
						entries.NewTableColumn(catalog.Label(textRunsError)),
					).
					Schema(func(s *Step) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&s.Name),
							entries.NewTextEntry(&s.Status).Badge().Labels(stepStatusLabels()...).Colors(stepStatusColors...),
							entries.NewTextEntry(&s.Tries),
							entries.NewTextEntry(&s.Error).Placeholder(catalog.Label(textPlaceholdersNone)),
						}
					}),
			)
		}).
		RecordActions(action.NewViewAction(), retry(), cancel()).
		ToolbarActions().
		ViewHeaderActions(retry(), cancel())
}
