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

// ScheduledTask is a task that the schedule monitor follows.
type ScheduledTask struct {
	Name           string     `json:"name"`
	Expression     string     `json:"expression"`
	Health         TaskHealth `json:"health"`
	LastFinishedAt *time.Time `json:"last_finished_at"`
	NextDueAt      *time.Time `json:"next_due_at"`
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
		task := ScheduledTask{Name: definition.Name, Expression: definition.CronExpression, Health: TaskHealthNotSynced}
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

func schedulePage[U User](viewAny ability.Ability[U]) *halogen.Page[struct{}, U] {
	return halogen.NewPage[struct{}](Catalog.Label(textScheduleTitle), viewAny).
		Slug("schedule").
		NavigationIcon(schema.IconCalendarClock).
		NavigationSort(5).
		NavigationBadgeFunc(scheduleBadge[U]).
		Table(halogen.NewSourceTable(ScheduledTasks[U]{},
			func(t *ScheduledTask) *string { return &t.Name },
			func(t *ScheduledTask) *table.Table {
				return table.New(
					table.NewTextColumn(&t.Name).Label(Catalog.Label(textScheduleTask)),
					table.NewTextColumn(&t.Health).Label(Catalog.Label(textScheduleHealth)).Badge().
						Labels(
							table.ValueLabel(TaskHealthHealthy, Catalog.Label(textScheduleHealthy)),
							table.ValueLabel(TaskHealthRunning, Catalog.Label(textScheduleRunning)),
							table.ValueLabel(TaskHealthFailed, Catalog.Label(textScheduleFailed)),
							table.ValueLabel(TaskHealthLate, Catalog.Label(textScheduleLate)),
							table.ValueLabel(TaskHealthNotSynced, Catalog.Label(textScheduleNotSynced)),
						).
						Colors(
							table.ValueColor(TaskHealthHealthy, schema.ColorSuccess),
							table.ValueColor(TaskHealthRunning, schema.ColorInfo),
							table.ValueColor(TaskHealthFailed, schema.ColorDanger),
							table.ValueColor(TaskHealthLate, schema.ColorDanger),
							table.ValueColor(TaskHealthNotSynced, schema.ColorWarning),
						),
					table.NewTextColumn(&t.Expression).Label(Catalog.Label(textScheduleRuns)),
					table.NewTextColumn(&t.LastFinishedAt).Label(Catalog.Label(textScheduleLastFinished)).Since().DateTimeTooltip().
						Placeholder(Catalog.Label(textScheduleNever)),
					table.NewTextColumn(&t.NextDueAt).Label(Catalog.Label(textScheduleNextDue)).DateTime().
						Placeholder(Catalog.Label(textScheduleSync)),
				).
					EmptyStateHeading(Catalog.Label(textScheduleEmptyHeading)).
					EmptyStateDescription(Catalog.Label(textScheduleEmptyDescription)).
					EmptyStateIcon(schema.IconCalendarClock).
					Paginated(25, 50, 100)
			},
		))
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
