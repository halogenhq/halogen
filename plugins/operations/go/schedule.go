package operations

import (
	"cmp"
	"context"
	"slices"
	"strconv"
	"time"

	monitor "github.com/spatie/laravel-schedule-monitor-go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// TaskHealth is how a scheduled task does.
type TaskHealth string

// The healths of a task. A task is NotSynced until schedule-monitor:sync
// runs.
const (
	TaskHealthHealthy   TaskHealth = "healthy"
	TaskHealthRunning   TaskHealth = "running"
	TaskHealthFailed    TaskHealth = "failed"
	TaskHealthLate      TaskHealth = "late"
	TaskHealthNotSynced TaskHealth = "not_synced"
)

var (
	taskHealthLabels = []i18n.ValueLabel{
		table.ValueLabel(TaskHealthHealthy, "Healthy"),
		table.ValueLabel(TaskHealthRunning, "Running"),
		table.ValueLabel(TaskHealthFailed, "Failed"),
		table.ValueLabel(TaskHealthLate, "Late"),
		table.ValueLabel(TaskHealthNotSynced, "Not synced"),
	}
	taskHealthColors = []schema.ValueColor{
		table.ValueColor(TaskHealthHealthy, schema.ColorSuccess),
		table.ValueColor(TaskHealthRunning, schema.ColorInfo),
		table.ValueColor(TaskHealthFailed, schema.ColorDanger),
		table.ValueColor(TaskHealthLate, schema.ColorDanger),
		table.ValueColor(TaskHealthNotSynced, schema.ColorWarning),
	}
)

// ScheduledRun is a run of a scheduled task, without its output, which may
// hold a secret.
type ScheduledRun struct {
	Outcome   RunOutcome `json:"outcome"`
	StartedAt time.Time  `json:"started_at"`
	Took      *string    `json:"took"`
	ExitCode  *int       `json:"exit_code"`
	Error     *string    `json:"error"`
}

// ScheduledTask is a task that the schedule monitor follows.
type ScheduledTask struct {
	Name           string     `json:"name"`
	Expression     string     `json:"expression"`
	Health         TaskHealth `json:"health"`
	LastFinishedAt *time.Time `json:"last_finished_at"`
	NextDueAt      *time.Time `json:"next_due_at"`
	// Runs are the newest runs, on the task's own page alone.
	Runs []ScheduledRun `json:"runs"`
}

func scheduledTasks(ctx context.Context) ([]ScheduledTask, error) {
	definitions, err := monitor.From(ctx).Definitions(ctx)
	if err != nil {
		return nil, err
	}
	statuses, err := monitor.From(ctx).Statuses(ctx)
	if err != nil {
		return nil, err
	}
	tasks := make([]ScheduledTask, len(definitions))
	for i, definition := range definitions {
		task := ScheduledTask{Name: definition.Name, Expression: definition.CronExpression, Health: TaskHealthNotSynced, Runs: []ScheduledRun{}}
		if at := slices.IndexFunc(statuses, func(s monitor.Status) bool { return s.Task.Name == definition.Name }); at >= 0 {
			status := statuses[at]
			task.Health = TaskHealth(status.Health)
			task.LastFinishedAt, task.NextDueAt = status.Task.LastFinishedAt, timeOf(status.NextDue)
		}
		tasks[i] = task
	}
	slices.SortFunc(tasks, func(a, b ScheduledTask) int { return cmp.Compare(a.Name, b.Name) })

	return tasks, nil
}

// ScheduledTasks lists the monitored tasks by name.
type ScheduledTasks[U User] struct{}

// Capabilities returns the key, the task's name, which orders the list.
func (ScheduledTasks[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

// Records returns the page of tasks that query asks for.
func (ScheduledTasks[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[ScheduledTask], error) {
	tasks, err := scheduledTasks(ctx)
	if err != nil {
		return halogen.SourcePage[ScheduledTask]{}, err
	}
	if len(query.Sort) > 0 && query.Sort[0].Descending {
		slices.Reverse(tasks)
	}
	first := min(query.Offset(), len(tasks))

	return halogen.SourcePage[ScheduledTask]{Rows: tasks[first:min(first+query.PerPage, len(tasks))], Total: new(len(tasks))}, nil
}

// Find returns the task whose name is key with its newest runs, or nil.
func (ScheduledTasks[U]) Find(ctx context.Context, key string, _ *U) (*ScheduledTask, error) {
	tasks, err := scheduledTasks(ctx)
	if err != nil {
		return nil, err
	}
	at := slices.IndexFunc(tasks, func(t ScheduledTask) bool { return t.Name == key })
	if at < 0 {
		return nil, nil
	}
	task := tasks[at]
	if task.Health != TaskHealthNotSynced {
		if task.Runs, err = newestRuns(ctx, key); err != nil {
			return nil, err
		}
	}

	return &task, nil
}

// Exists reports whether the monitor follows a task whose name is key.
func (ScheduledTasks[U]) Exists(ctx context.Context, key string) (bool, error) {
	definitions, err := monitor.From(ctx).Definitions(ctx)

	return slices.ContainsFunc(definitions, func(d monitor.Definition) bool { return d.Name == key }), err
}

// The monitor logs a run's start and its end, newest first, and the end knows
// how long the run took.
func newestRuns(ctx context.Context, task string) ([]ScheduledRun, error) {
	logs, err := monitor.From(ctx).Logs(ctx, task)
	if err != nil {
		return nil, err
	}
	runs := []ScheduledRun{}
	for _, log := range logs {
		if len(runs) == shownRuns {
			break
		}
		run := ScheduledRun{StartedAt: log.CreatedAt}
		switch log.Type {
		case monitor.Finished:
			run.Outcome = RunOutcomeSucceeded
		case monitor.Failed:
			run.Outcome = RunOutcomeFailed
		case monitor.Skipped:
			run.Outcome = RunOutcomeSkipped
		default:
			continue
		}
		if seconds, ok := log.Meta.V["runtime"].(float64); ok {
			milliseconds := int64(seconds * 1000)
			run.StartedAt = log.CreatedAt.Add(-time.Duration(milliseconds) * time.Millisecond)
			run.Took = took(ctx, &milliseconds)
		}
		if code, ok := log.Meta.V["exit_code"].(float64); ok {
			run.ExitCode = new(int(code))
		}
		if message, ok := log.Meta.V["failure_message"].(string); ok {
			run.Error = textOf(message)
		}
		runs = append(runs, run)
	}

	return runs, nil
}

func scheduledTasksResource[U User](viewAny ability.Ability[U]) *halogen.StoreResource[ScheduledTask, U] {
	return halogen.NewStoreResource(ScheduledTasks[U]{}, func(t *ScheduledTask) *string { return &t.Name }).
		Slug("schedule").
		Policy(policy[ScheduledTask](viewAny)).
		ModelLabel("scheduled task").
		PluralModelLabel("scheduled tasks").
		NavigationLabel("Schedule").
		NavigationIcon(schema.IconCalendarClock).
		NavigationSort(5).
		NavigationBadgeFunc(scheduleBadge[U]).
		RecordTitleAttribute(func(t *ScheduledTask) *string { return &t.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		Table(func(t *ScheduledTask) *table.Table {
			return table.New(
				table.NewTextColumn(&t.Name).Label("Task"),
				table.NewTextColumn(&t.Health).Label("Health").Badge().
					Labels(taskHealthLabels...).Colors(taskHealthColors...),
				table.NewTextColumn(&t.Expression).Label("Runs"),
				table.NewTextColumn(&t.LastFinishedAt).Label("Last finished").Since().DateTimeTooltip().
					Placeholder("Never"),
				table.NewTextColumn(&t.NextDueAt).Label("Next due").DateTime().
					Placeholder("Run schedule-monitor:sync"),
			).
				EmptyStateHeading("No tasks").
				EmptyStateDescription("The schedule monitor follows none.").
				EmptyStateIcon(schema.IconCalendarClock).
				Paginated(25, 50, 100)
		}).
		Infolist(func(t *ScheduledTask) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&t.Name).Label("Task"),
				entries.NewTextEntry(&t.Health).Label("Health").Badge().
					Labels(taskHealthLabels...).Colors(taskHealthColors...),
				entries.NewTextEntry(&t.Expression).Label("Runs"),
				entries.NewTextEntry(&t.NextDueAt).Label("Next due").DateTime().
					Placeholder("Run schedule-monitor:sync"),
				entries.NewRepeatableEntry(&t.Runs).
					Label("Newest runs").
					ColumnSpanFull().
					Table(
						entries.NewTableColumn("Started"),
						entries.NewTableColumn("Outcome"),
						entries.NewTableColumn("Took"),
						entries.NewTableColumn("Exit code"),
						entries.NewTableColumn("Error"),
					).
					Schema(func(r *ScheduledRun) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&r.StartedAt).DateTime(),
							entries.NewTextEntry(&r.Outcome).Badge().EnumLabels(runOutcomes...).EnumColors(runOutcomes...),
							entries.NewTextEntry(&r.Took).Placeholder("Unknown"),
							entries.NewTextEntry(&r.ExitCode).Placeholder("None"),
							entries.NewTextEntry(&r.Error).Placeholder("None"),
						}
					}),
			)
		}).
		RecordActions(action.NewViewAction()).
		ToolbarActions()
}

// What needs someone: a task that failed or is late, and one that isn't
// synced.
func scheduleBadge[U User](ctx context.Context, _ *U) (*schema.NavigationBadge, error) {
	tasks, err := scheduledTasks(ctx)
	if err != nil {
		return nil, err
	}
	failing, notSynced := 0, 0
	for _, task := range tasks {
		switch task.Health {
		case TaskHealthFailed, TaskHealthLate:
			failing++
		case TaskHealthNotSynced:
			notSynced++
		}
	}
	switch {
	case failing > 0:
		return &schema.NavigationBadge{Label: strconv.Itoa(failing + notSynced), Color: schema.ColorDanger}, nil
	case notSynced > 0:
		return &schema.NavigationBadge{Label: strconv.Itoa(notSynced), Color: schema.ColorWarning}, nil
	default:
		return nil, nil
	}
}
