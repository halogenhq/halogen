package operations

import (
	"cmp"
	"context"
	"slices"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"
)

const (
	// Its actions' events name the resource by it, so it is one that an
	// application's own resource hardly takes.
	tasksSlug = "operations-tasks"
	// shownRuns is how many runs a task's own page lists.
	shownRuns = 25
)

// TaskAction is work that the application lets its staff start, as the
// plugin's Tasks takes it.
type TaskAction[U User] struct {
	name    string
	queued  bool
	queuing bool
	shown   func(ctx context.Context) (schema.Action, error)
	item    func() action.Item
}

// NewTask returns the task that task runs: a queued record action on the
// plugin's Task, whose Authorize says who starts it. The Tasks page shows it
// on its own row, whatever its definition's VisibleFunc says.
func NewTask[U User, I any](task action.Record[Task, U, I]) *TaskAction[U] {
	t := &TaskAction[U]{
		shown: func(ctx context.Context) (schema.Action, error) { return action.NewRecordAction(task).Schema(ctx) },
	}
	t.item = func() action.Item {
		return action.NewRecordAction(task).VisibleFunc(func(row *Task) bool { return row.Name == t.name })
	}
	// A definition that doesn't hold fails again as the panel registers the
	// action, and says where it is.
	if shown, err := t.shown(context.Background()); err == nil {
		t.name, t.queued = shown.Name, shown.Queued != nil && *shown.Queued
	}

	return t
}

// Queuing says that the task puts its work on a queue and ends before it, so
// that its runs read Queued in place of Succeeded.
func (t *TaskAction[U]) Queuing() *TaskAction[U] {
	t.queuing = true

	return t
}

// TaskRun is a run of a task.
type TaskRun struct {
	Outcome   RunOutcome `json:"outcome"`
	StartedAt *time.Time `json:"started_at"`
	Took      *string    `json:"took"`
	StartedBy *string    `json:"started_by"`
}

// Task is work that the application names and its staff starts. Its action is
// an action.Record on it.
type Task struct {
	// Name is the name of the task's action.
	Name  string `json:"name"`
	Label string `json:"label"`
	// Description is what the action's confirmation says.
	Description *string     `json:"description"`
	Outcome     *RunOutcome `json:"outcome"`
	LastRunAt   *time.Time  `json:"last_run_at"`
	StartedBy   *string     `json:"started_by"`
	// Runs are the newest runs, on the task's own page alone.
	Runs []TaskRun `json:"runs"`
}

// taskList lists the tasks that the plugin names, in their order, each with
// its runs under the request's tenant.
type taskList[U User] struct{ plugin *Plugin[U] }

// Capabilities returns the key, the action's name.
func (taskList[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

// Records returns the page of tasks that query asks for.
func (l taskList[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[Task], error) {
	tasks := l.plugin.tasks
	page := halogen.SourcePage[Task]{Total: new(len(tasks))}
	first := min(query.Offset(), len(tasks))
	for _, task := range tasks[first:min(first+query.PerPage, len(tasks))] {
		read, err := l.read(ctx, task, 1)
		if err != nil {
			return page, err
		}
		page.Rows = append(page.Rows, *read)
	}

	return page, nil
}

// Find returns the task whose action's name is key with its newest runs, or
// nil.
func (l taskList[U]) Find(ctx context.Context, key string, _ *U) (*Task, error) {
	at := slices.IndexFunc(l.plugin.tasks, func(t *TaskAction[U]) bool { return t.name == key })
	if at < 0 {
		return nil, nil
	}

	return l.read(ctx, l.plugin.tasks[at], shownRuns)
}

// Exists reports whether a task's action has the name key.
func (l taskList[U]) Exists(_ context.Context, key string) (bool, error) {
	return slices.ContainsFunc(l.plugin.tasks, func(t *TaskAction[U]) bool { return t.name == key }), nil
}

func (l taskList[U]) read(ctx context.Context, task *TaskAction[U], most int) (*Task, error) {
	shown, err := task.shown(ctx)
	if err != nil {
		return nil, err
	}
	query := model.Query[FinishedJob]().
		WhereEq("kind", string(RunKindTask)).
		WhereEq("name", task.name).
		WhereEq("panel", l.plugin.path)
	if tenant, ok := tenancy.ID(ctx); ok {
		query = query.WhereEq("tenant", tenant)
	} else {
		query = query.WhereNull("tenant")
	}
	rows, err := query.OrderByDesc("id").Limit(most).Get(ctx)
	if err != nil {
		return nil, err
	}
	starters := make([]starter, len(rows))
	for i := range rows {
		starters[i] = starterOf(&rows[i])
	}
	names, err := namesOf[U](ctx, starters)
	if err != nil {
		return nil, err
	}
	found := &Task{Name: task.name, Label: shown.Label, Description: shown.ModalDescription, Runs: make([]TaskRun, len(rows))}
	for i, row := range rows {
		found.Runs[i] = TaskRun{
			Outcome:   outcomeOf(ctx, row),
			StartedAt: cmp.Or(row.StartedAt, row.FinishedAt),
			Took:      took(ctx, row.DurationMS),
			StartedBy: textOf(names[starters[i]]),
		}
	}
	if len(rows) > 0 {
		last := found.Runs[0]
		found.Outcome, found.LastRunAt, found.StartedBy = &last.Outcome, last.StartedAt, last.StartedBy
	}

	return found, nil
}

// A run that lost its worker shows so before halogen:prune ends it.
func outcomeOf(ctx context.Context, run FinishedJob) RunOutcome {
	if run.FinishedAt == nil && run.StartedAt != nil && run.StartedAt.Before(date.Now(ctx).Add(-lostAfter)) {
		return RunOutcomeFailed
	}

	return run.Outcome
}

func tasksResource[U User](plugin *Plugin[U]) *halogen.StoreResource[Task, U] {
	actions := func() []action.Item {
		items := make([]action.Item, len(plugin.tasks))
		for i, task := range plugin.tasks {
			items[i] = task.item()
		}

		return items
	}

	return halogen.NewStoreResource(taskList[U]{plugin}, func(t *Task) *string { return &t.Name }).
		Slug(tasksSlug).
		Policy(policy[Task](plugin.viewAny)).
		ModelLabel("task").
		PluralModelLabel("tasks").
		NavigationLabel("Tasks").
		NavigationIcon(schema.IconCirclePlay).
		NavigationSort(6).
		RecordTitleAttribute(func(t *Task) *string { return &t.Label }).
		WithoutCreatePage().
		WithoutEditPage().
		Table(func(t *Task) *table.Table {
			return table.New(
				table.NewTextColumn(&t.Label).Label("Task").Description(&t.Description),
				table.NewTextColumn(&t.LastRunAt).Label("Last run").Since().DateTimeTooltip().
					Placeholder("Never"),
				table.NewTextColumn(&t.Outcome).Label("Outcome").Badge().
					EnumLabels(runOutcomes...).EnumColors(runOutcomes...),
				table.NewTextColumn(&t.StartedBy).Label("Started by"),
			).
				Poll(10*time.Second).
				EmptyStateHeading("No tasks").
				EmptyStateIcon(schema.IconCirclePlay).
				Paginated(25, 50, 100)
		}).
		Infolist(func(t *Task) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&t.Description).Label("Description").ColumnSpanFull().
					Placeholder("None"),
				entries.NewRepeatableEntry(&t.Runs).
					Label("Newest runs").
					ColumnSpanFull().
					Table(
						entries.NewTableColumn("Started"),
						entries.NewTableColumn("Outcome"),
						entries.NewTableColumn("Took"),
						entries.NewTableColumn("Started by"),
					).
					Schema(func(r *TaskRun) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&r.StartedAt).DateTime(),
							entries.NewTextEntry(&r.Outcome).Badge().EnumLabels(runOutcomes...).EnumColors(runOutcomes...),
							entries.NewTextEntry(&r.Took).Placeholder("Unknown"),
							entries.NewTextEntry(&r.StartedBy).Placeholder("Unknown"),
						}
					}),
			)
		}).
		RecordActions(actions()...).
		ToolbarActions().
		ViewHeaderActions(actions()...)
}
