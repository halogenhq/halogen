package operations

import (
	"cmp"
	"context"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

const (
	runsTable = "halogen_operations_runs"
	// keptJobs is how long the finished jobs stay when no panel says.
	keptJobs = 7 * 24 * time.Hour
	// A run without an end after a day lost its worker.
	lostAfter = 24 * time.Hour
)

// RunKind is what a row of the finished jobs ran.
type RunKind string

// The kinds of a row. An action is one that a panel runs on the queue.
const (
	RunKindJob    RunKind = "job"
	RunKindAction RunKind = "action"
	RunKindTask   RunKind = "task"
)

var runKinds = []RunKind{RunKindJob, RunKindAction, RunKindTask}

// Label returns the kind's name, in English.
func (k RunKind) Label() string {
	switch k {
	case RunKindAction:
		return "Panel action"
	case RunKindTask:
		return "Task"
	default:
		return "Job"
	}
}

// RunOutcome is how a job, an action or a task ended.
type RunOutcome string

// The outcomes. Only an action or a task is Running, a task that puts its
// work on a queue ends Queued, and a job that was deleted or debounced, or
// whose model is gone, is Skipped.
const (
	RunOutcomeRunning   RunOutcome = "running"
	RunOutcomeSucceeded RunOutcome = "succeeded"
	RunOutcomeQueued    RunOutcome = "queued"
	RunOutcomeFailed    RunOutcome = "failed"
	RunOutcomeCancelled RunOutcome = "cancelled"
	RunOutcomeSkipped   RunOutcome = "skipped"
)

var runOutcomes = []RunOutcome{RunOutcomeRunning, RunOutcomeSucceeded, RunOutcomeQueued, RunOutcomeFailed, RunOutcomeCancelled, RunOutcomeSkipped}

var runOutcomeNames = map[RunOutcome]string{
	RunOutcomeRunning: "Running", RunOutcomeSucceeded: "Succeeded", RunOutcomeQueued: "Queued",
	RunOutcomeFailed: "Failed", RunOutcomeCancelled: "Cancelled", RunOutcomeSkipped: "Skipped",
}

// Label returns the outcome's name, in English.
func (o RunOutcome) Label() string { return runOutcomeNames[o] }

// Color returns the color of the outcome's badge.
func (o RunOutcome) Color() schema.Color {
	switch o {
	case RunOutcomeRunning, RunOutcomeQueued:
		return schema.ColorInfo
	case RunOutcomeSucceeded:
		return schema.ColorSuccess
	case RunOutcomeFailed:
		return schema.ColorDanger
	default:
		return schema.ColorGray
	}
}

// FinishedJob is a job or a queued action that ended, or a task that may
// still run. It holds no payload, input, output or error.
type FinishedJob struct {
	ID    int64   `json:"id"`
	RunID string  `json:"run_id"`
	Kind  RunKind `json:"kind"`
	// Name is the job's registered name, or the action's.
	Name       string     `json:"name"`
	Label      string     `json:"label"`
	Connection *string    `json:"connection"`
	Queue      *string    `json:"queue"`
	Attempts   *int       `json:"attempts"`
	Outcome    RunOutcome `json:"outcome"`
	DurationMS *int64     `json:"duration_ms" db:"duration_ms"`
	StartedAt  *time.Time `json:"started_at"`
	FinishedAt *time.Time `json:"finished_at"`
	Panel      *string    `json:"panel"`
	Tenant     *string    `json:"tenant"`
	// UserID is the key of the user who started an action or a task.
	UserID *string `json:"user_id"`
}

// TableName returns the table of the plugin's migration.
func (FinishedJob) TableName() string { return runsTable }

// recorder is what the application's panels ask the plugin to keep, which
// each adds as it boots.
type recorder struct {
	jobs      bool
	without   map[string]bool
	retention time.Duration
	queuing   map[string]bool
	// users is the type of each panel's users, by the panel's path.
	users map[string]reflect.Type
}

func recorderOf(ctx context.Context) *recorder { return laravel.ServicesOf[*recorder](ctx) }

func (r *recorder) keepJobs(retention time.Duration, without []string) {
	// Two panels share the table, so the shorter period holds.
	if !r.jobs || retention < r.retention {
		r.retention = retention
	}
	r.jobs = true
	if r.without == nil {
		r.without = map[string]bool{}
	}
	for _, name := range without {
		r.without[name] = true
	}
}

// The jobs of a queued action are left out: it has one row, by its events.
func (r *recorder) keepsJob(name string) bool {
	return r.jobs && !strings.HasPrefix(name, "halogen.actions.") && !r.without[name]
}

func (r *recorder) keeps(kind RunKind) bool { return r.jobs || kind == RunKindTask }

// An error is reported and dropped: a job that ran doesn't fail for the row
// that it lacks.
func reporting[E any](keep func(ctx context.Context, event E) error) func(context.Context, E) error {
	return func(ctx context.Context, event E) error {
		if err := keep(ctx, event); err != nil {
			laravel.Report(ctx, err)
		}

		return nil
	}
}

func jobEnded(ctx context.Context, event queue.JobProcessed) error {
	var outcome RunOutcome
	switch event.Outcome {
	case queue.Succeeded:
		outcome = RunOutcomeSucceeded
	case queue.Failed:
		outcome = RunOutcomeFailed
	case queue.Deleted, queue.Debounced, queue.MissingModels:
		outcome = RunOutcomeSkipped
	default:
		// The job runs again, and ends then.
		return nil
	}
	job := event.Job
	if !recorderOf(ctx).keepsJob(job.Name) {
		return nil
	}
	row := db.Values{
		"run_id":      string(job.ID),
		"kind":        string(RunKindJob),
		"name":        short(job.Name),
		"label":       short(job.Name),
		"connection":  short(job.Connection),
		"queue":       short(job.Queue),
		"attempts":    job.Attempt,
		"outcome":     string(outcome),
		"duration_ms": event.Duration.Milliseconds(),
		"finished_at": date.Now(ctx),
	}
	inserted, err := db.Table(runsTable).InsertOrIgnore(ctx, row)
	if err != nil || inserted > 0 {
		return err
	}
	// A failed job that was retried: its last end is the newest row.
	if _, err := db.Table(runsTable).WhereEq("run_id", string(job.ID)).Delete(ctx); err != nil {
		return err
	}

	return db.Table(runsTable).Insert(ctx, row)
}

func actionStarted(ctx context.Context, event halogen.QueuedActionStarted) error {
	kind := kindOf(event.Resource)
	if !recorderOf(ctx).keeps(kind) {
		return nil
	}
	row := runRow(kind, event)
	row["outcome"], row["started_at"] = string(RunOutcomeRunning), date.Now(ctx)
	_, err := db.Table(runsTable).InsertOrIgnore(ctx, row)

	return err
}

func actionEnded(ctx context.Context, event halogen.QueuedActionEnded) error {
	kind := kindOf(event.Resource)
	if !recorderOf(ctx).keeps(kind) {
		return nil
	}
	// It failed, or ended in a way that Halogen adds.
	outcome := RunOutcomeFailed
	switch {
	case event.End == halogen.QueuedActionEndCancelled:
		outcome = RunOutcomeCancelled
	case event.End == halogen.QueuedActionEndFinished && kind == RunKindTask && recorderOf(ctx).queuing[event.Action]:
		outcome = RunOutcomeQueued
	case event.End == halogen.QueuedActionEndFinished:
		outcome = RunOutcomeSucceeded
	}
	now := date.Now(ctx)
	started, err := model.Query[FinishedJob]().WhereEq("run_id", event.Run).Limit(1).Get(ctx)
	if err != nil {
		return err
	}
	if len(started) == 0 {
		// A run that was cancelled before a worker took it never started.
		row := runRow(kind, halogen.QueuedActionStarted{
			Run: event.Run, Panel: event.Panel, Tenant: event.Tenant, Action: event.Action, Label: event.Label, Actor: event.Actor,
		})
		row["outcome"], row["finished_at"] = string(outcome), now
		_, err := db.Table(runsTable).InsertOrIgnore(ctx, row)

		return err
	}
	end := db.Values{"outcome": string(outcome), "finished_at": now}
	if at := started[0].StartedAt; at != nil {
		end["duration_ms"] = now.Sub(*at).Milliseconds()
	}
	_, err = db.Table(runsTable).WhereEq("id", started[0].ID).Update(ctx, end)

	return err
}

// The plugin's tasks are the actions of one resource, which a cluster files
// under its own path.
func kindOf(resource string) RunKind {
	if resource[strings.LastIndex(resource, "/")+1:] == tasksSlug {
		return RunKindTask
	}

	return RunKindAction
}

func runRow(kind RunKind, event halogen.QueuedActionStarted) db.Values {
	row := db.Values{
		"run_id": event.Run,
		"kind":   string(kind),
		"name":   short(event.Action),
		"label":  short(event.Label),
		"panel":  short(event.Panel),
	}
	if event.Tenant != "" {
		row["tenant"] = short(event.Tenant)
	}
	if event.Actor != "" {
		row["user_id"] = short(event.Actor)
	}

	return row
}

// What a string column holds on every database.
func short(text string) string {
	if characters := []rune(text); len(characters) > 255 {
		return string(characters[:255])
	}

	return text
}

// prune ends the runs whose worker died, and deletes the rows past their
// time: a task's runs after a year.
func prune(ctx context.Context) (int64, error) {
	now := date.Now(ctx)
	_, err := db.Table(runsTable).WhereNull("finished_at").WhereLt("started_at", now.Add(-lostAfter)).
		Update(ctx, db.Values{"outcome": string(RunOutcomeFailed), "finished_at": now})
	if err != nil {
		return 0, err
	}
	retention := recorderOf(ctx).retention
	if retention == 0 {
		retention = keptJobs
	}
	jobs, err := db.Table(runsTable).WhereNe("kind", string(RunKindTask)).WhereLt("finished_at", now.Add(-retention)).Delete(ctx)
	if err != nil {
		return 0, err
	}
	tasks, err := db.Table(runsTable).WhereEq("kind", string(RunKindTask)).WhereLt("finished_at", now.AddDate(-1, 0, 0)).Delete(ctx)

	return jobs + tasks, err
}

// took returns how long a run took, such as 340 ms, 12.3 s or 3 min 12 s, or
// nil for one that doesn't know.
func took(ctx context.Context, milliseconds *int64) *string {
	if milliseconds == nil {
		return nil
	}
	length := time.Duration(*milliseconds) * time.Millisecond
	var text string
	switch {
	case length < time.Second:
		text = lang.Get(ctx, ":count ms", "count", *milliseconds)
	case length < time.Minute:
		tenths := *milliseconds / 100
		text = lang.Get(ctx, ":count s", "count", strconv.FormatInt(tenths/10, 10)+"."+strconv.FormatInt(tenths%10, 10))
	default:
		text = lang.Get(ctx, ":minutes min :seconds s", "minutes", int64(length/time.Minute), "seconds", int64(length%time.Minute/time.Second))
	}

	return new(beforeUnit.ReplaceAllString(text, "\u00a0$1"))
}

// A line breaks before a number alone, so that none parts a number from its unit.
var beforeUnit = regexp.MustCompile(` (\D)`)

// starter is who started a run: the path of its panel and the user's key.
type starter struct{ panel, user string }

func starterOf(job *FinishedJob) starter {
	var by starter
	if job.Panel != nil {
		by.panel = *job.Panel
	}
	if job.UserID != nil {
		by.user = *job.UserID
	}

	return by
}

// namesOf returns the names of who started the runs. One whom the
// application doesn't find goes by the key, as does one whose panel has users
// of another type, whose key is someone else's here.
func namesOf[U User](ctx context.Context, starters []starter) (map[starter]string, error) {
	names := map[starter]string{}
	for _, by := range starters {
		if _, known := names[by]; known || by.user == "" {
			continue
		}
		names[by] = by.user
		if recorderOf(ctx).users[by.panel] != reflect.TypeFor[U]() {
			continue
		}
		user, err := (auth.ModelUsers[U]{}).Find(ctx, by.user)
		if err != nil {
			return nil, err
		}
		if user == nil {
			continue
		}
		if names[by], err = halogen.UserNameOf(ctx, user); err != nil {
			return nil, err
		}
	}

	return names, nil
}

// people returns the users who started the panel's actions and tasks, by name.
func (p *Plugin[U]) people(ctx context.Context, _ *U) ([]schema.SelectOption, error) {
	keys, err := model.Query[FinishedJob]().
		WhereIn("kind", []string{string(RunKindAction), string(RunKindTask)}).
		WhereEq("panel", p.path).
		WhereNotNull("user_id").
		Distinct().Pluck[string](ctx, "user_id")
	if err != nil {
		return nil, err
	}
	starters := make([]starter, len(keys))
	for i, key := range keys {
		starters[i] = starter{p.path, key}
	}
	names, err := namesOf[U](ctx, starters)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, 0, len(names))
	for by, name := range names {
		options = append(options, schema.SelectOption{Value: by.user, Label: name})
	}
	slices.SortFunc(options, func(a, b schema.SelectOption) int { return cmp.Compare(a.Label, b.Label) })

	return options, nil
}
