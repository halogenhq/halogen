package halogen

import (
	"context"
	"reflect"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/model"
	"go.laravel.com/queue"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// panelJobs makes the jobs of a panel: a payload holds its user as the application's own model, which the queue
// reads again, and hands the rest to the engine.
type panelJobs interface {
	register(app *laravel.Registrar)
	registerTransfers(app *laravel.Registrar)
	registerDiscussions(app *laravel.Registrar)
	// user returns the user with the key id, or the error of a missing record.
	user(ctx context.Context, id string) (auth.Authenticatable, error)

	runChunk(run queuedRun, chunk int, user auth.Authenticatable) queue.Job
	runFinished(run queuedRun, user auth.Authenticatable) queue.Job
	exportPlan(export queuedExport, user auth.Authenticatable) queue.Job
	exportRange(export queuedExport, index int, user auth.Authenticatable) queue.Job
	exportDone(export queuedExport, user auth.Authenticatable) queue.Job
	importWorkflow(run queuedImport) any
	importChunk(run queuedImport, chunk int, id workflow.RunID, user auth.Authenticatable) queue.Job
	discussionEmail(user string, delivery discussion.Delivery) queue.Job
	answerDiscussion(user string, question askedQuestion) queue.Job
}

type jobsOf[U auth.Authenticatable] struct{}

func (jobsOf[U]) register(app *laravel.Registrar) {
	app.Jobs(queuedRunChunk[U]{}, queuedRunFinished[U]{}, queuedRunFinish[U]{})
}

func (jobsOf[U]) registerTransfers(app *laravel.Registrar) {
	app.Jobs(exportPlan[U]{}, exportRange[U]{}, exportDone[U]{}, exportFinish[U]{}, importChunk[U]{}, importBatchFinished{})
	app.Workflows(importWorkflow[U]{})
}

func (jobsOf[U]) registerDiscussions(app *laravel.Registrar) {
	app.Jobs(SendDiscussionEmail[U]{}, AnswerDiscussion[U]{})
}

func (jobsOf[U]) user(ctx context.Context, id string) (auth.Authenticatable, error) {
	user, err := model.Find[U](ctx, id)
	if err != nil {
		return nil, err
	}

	return users.Held(&user), nil
}

func (jobsOf[U]) runChunk(run queuedRun, chunk int, user auth.Authenticatable) queue.Job {
	return queuedRunChunk[U]{Run: run, Chunk: chunk, User: users.As[U](user)}
}

func (jobsOf[U]) runFinished(run queuedRun, user auth.Authenticatable) queue.Job {
	return queuedRunFinished[U]{Run: run, User: users.As[U](user)}
}

func (jobsOf[U]) exportPlan(export queuedExport, user auth.Authenticatable) queue.Job {
	return exportPlan[U]{Export: export, User: users.As[U](user)}
}

func (jobsOf[U]) exportRange(export queuedExport, index int, user auth.Authenticatable) queue.Job {
	return exportRange[U]{Export: export, Range: index, User: users.As[U](user)}
}

func (jobsOf[U]) exportDone(export queuedExport, user auth.Authenticatable) queue.Job {
	return exportDone[U]{Export: export, User: users.As[U](user)}
}

func (jobsOf[U]) importWorkflow(run queuedImport) any {
	return importWorkflow[U]{Import: run}
}

func (jobsOf[U]) importChunk(run queuedImport, chunk int, id workflow.RunID, user auth.Authenticatable) queue.Job {
	return importChunk[U]{Import: run, Chunk: chunk, Run: id, User: users.As[U](user)}
}

func (jobsOf[U]) discussionEmail(user string, delivery discussion.Delivery) queue.Job {
	return SendDiscussionEmail[U]{User: user, delivery: delivery}
}

func (jobsOf[U]) answerDiscussion(user string, question askedQuestion) queue.Job {
	return AnswerDiscussion[U]{User: user, question: question}
}

// Panels of different user types need jobs of their own.
func jobName[U any](name string) string {
	return name + ":" + reflect.TypeFor[U]().String()
}

type queuedRunChunk[U auth.Authenticatable] struct {
	Run   queuedRun `json:"run"`
	Chunk int       `json:"chunk"`
	User  *U        `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the run started on.
func (j queuedRunChunk[U]) Resource() string { return j.Run.Origin.Resource }

// JobName names the job for the panel's user type.
func (queuedRunChunk[U]) JobName() string { return jobName[U]("halogen.actions.queued") }

// JobOptions runs the job once, since a second try would run its records
// again, for the action's timeout, a minute by default.
func (j queuedRunChunk[U]) JobOptions() queue.Options {
	return queue.Options{Tries: 1, Timeout: time.Duration(j.Run.Timeout)}
}

// Outcomes reads this job's results before the finishing job clears them.
func (j queuedRunChunk[U]) Outcomes(ctx context.Context) ([]schema.RecordOutcome, error) {
	outcomes, _, err := cache.Get[queuedOutcomes](ctx, j.Run.outcomeKey(j.Chunk))
	return outcomes.Records, err
}

// Handle runs the action on the chunk's records, as the user, under the
// panel and the tenant of the request that queued it, once the panel still
// admits the user and they still belong to the tenant, and keeps what it
// did with each record for the run's notification. A record that the
// action no longer offers the user is rejected, not an error of the job.
func (j queuedRunChunk[U]) Handle(ctx context.Context) error {
	return j.Run.runChunk(ctx, j.Chunk, users.Held(j.User))
}

// A callback runs once and its error is only logged, so it queues queuedRunFinish, which the queue retries.
type queuedRunFinished[U auth.Authenticatable] struct {
	Run  queuedRun `json:"run"`
	User *U        `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the run started on.
func (j queuedRunFinished[U]) Resource() string { return j.Run.Origin.Resource }

// JobName names the callback for the panel's user type.
func (queuedRunFinished[U]) JobName() string {
	return jobName[U]("halogen.actions.queued.finished")
}

// Finally queues the job that tells the user how the run went.
func (j queuedRunFinished[U]) Finally(ctx context.Context, batch *queue.Batch) error {
	_, err := queue.Dispatch(ctx, queuedRunFinish[U]{Run: j.Run, Cancelled: batch.Cancelled(), User: j.User})

	return err
}

type queuedRunFinish[U auth.Authenticatable] struct {
	Run       queuedRun `json:"run"`
	Cancelled bool      `json:"cancelled,omitzero"`
	User      *U        `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the run started on.
func (j queuedRunFinish[U]) Resource() string { return j.Run.Origin.Resource }

// JobName names the job for the panel's user type.
func (queuedRunFinish[U]) JobName() string {
	return jobName[U]("halogen.actions.queued.finish")
}

// JobOptions retries the job.
func (queuedRunFinish[U]) JobOptions() queue.Options {
	return queue.Options{Tries: finishTries, Backoff: []time.Duration{finishBackoff}}
}

// Handle sends the run's notification, in the words of the request that
// queued it, whether the panel still admits the user or not, then forgets
// what its jobs did.
func (j queuedRunFinish[U]) Handle(ctx context.Context) error {
	return j.Run.finish(ctx, j.Cancelled, users.Held(j.User))
}

type exportPlan[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportPlan[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the job for the panel's user type.
func (exportPlan[U]) JobName() string { return jobName[U]("halogen.exports.plan") }

// JobOptions retries the plan, and gives it time for a long list.
func (exportPlan[U]) JobOptions() queue.Options { return exportOptions(exportPlanTimeout) }

// Handle plans the export and queues its batch, unless an earlier try did.
func (j exportPlan[U]) Handle(ctx context.Context) error {
	return j.Export.plan(ctx, users.Held(j.User))
}

// Failed queues the job that tells the user that the export failed.
func (j exportPlan[U]) Failed(ctx context.Context, _ error) error {
	return abandonExport(ctx, j.Export, j.User)
}

type exportRange[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	Range  int          `json:"range"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportRange[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the job for the panel's user type.
func (exportRange[U]) JobName() string { return jobName[U]("halogen.exports.range") }

// JobOptions retries the range, whose part a second try writes again.
func (exportRange[U]) JobOptions() queue.Options { return exportOptions(exportRangeTimeout) }

// Handle writes the range's part of the file.
func (j exportRange[U]) Handle(ctx context.Context) error {
	return j.Export.writeRange(ctx, users.Held(j.User), j.Range)
}

// A callback runs once and its error is only logged, so it queues exportFinish, which the queue retries.
type exportDone[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportDone[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the callback for the panel's user type.
func (exportDone[U]) JobName() string { return jobName[U]("halogen.exports.done") }

// Then queues the job that writes the file and sends its link.
func (j exportDone[U]) Then(ctx context.Context) error {
	_, err := queue.Dispatch(ctx, exportFinish[U]{Export: j.Export, User: j.User})

	return err
}

// Catch queues the job that tells the user that the export failed.
func (j exportDone[U]) Catch(ctx context.Context, _ error) error {
	return abandonExport(ctx, j.Export, j.User)
}

type exportFinish[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	// Abandoned says that an earlier job failed for good.
	Abandoned bool `json:"abandoned,omitzero"`
	User      *U   `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportFinish[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the job for the panel's user type.
func (exportFinish[U]) JobName() string { return jobName[U]("halogen.exports.finish") }

// JobOptions retries the job, and gives it the plan's timeout, since it
// writes the whole file.
func (exportFinish[U]) JobOptions() queue.Options { return exportOptions(exportPlanTimeout) }

// Handle writes the file and sends its link, or tells the user that the
// export failed and deletes what it wrote.
func (j exportFinish[U]) Handle(ctx context.Context) error {
	if j.Abandoned {
		return jobError(j.Export.abandon(ctx, users.Held(j.User)))
	}

	return j.Export.finish(ctx, users.Held(j.User))
}

// Failed queues the job that tells the user that the export failed, once
// the file can't be written.
func (j exportFinish[U]) Failed(ctx context.Context, _ error) error {
	if j.Abandoned {
		return nil
	}

	return abandonExport(ctx, j.Export, j.User)
}

func exportOptions(timeout time.Duration) queue.Options {
	return queue.Options{Tries: finishTries, Backoff: []time.Duration{finishBackoff}, Timeout: timeout}
}

func abandonExport[U auth.Authenticatable](ctx context.Context, export queuedExport, user *U) error {
	_, err := queue.Dispatch(ctx, exportFinish[U]{Export: export, Abandoned: true, User: user})

	return err
}

// Each step is recorded, so the run resumes at the batch it waited for, and the files go last, once the user is told.
type importWorkflow[U auth.Authenticatable] struct {
	Import queuedImport `json:"import"`
}

// WorkflowName names the workflow for the panel's user type. The run's
// resource and relation are its attributes.
func (importWorkflow[U]) WorkflowName() string { return importWorkflowName(reflect.TypeFor[U]()) }

// Resource returns the slug of the resource that the run imports into.
func (w importWorkflow[U]) Resource() string { return w.Import.Origin.Resource }

// Tokens returns the tokens of the run's batches, which it claims at its
// start.
func (w importWorkflow[U]) Tokens() []string { return w.Import.tokens() }

// Handle runs the import's steps.
func (w importWorkflow[U]) Handle(run *workflow.Run) error { return w.Import.run(run, jobsOf[U]{}) }

// Failed tells the user who started the import that it stopped. The rows
// written before it stopped stay written, and the import's files and the
// record of its rows stay until the panel's prune deletes them past its
// ExportsRetention, so that "Try again" resumes it while they are kept.
func (w importWorkflow[U]) Failed(ctx context.Context, _ error) error {
	return w.Import.fail(ctx, jobsOf[U]{})
}

type importChunk[U auth.Authenticatable] struct {
	Import queuedImport   `json:"import"`
	Chunk  int            `json:"chunk"`
	Run    workflow.RunID `json:"run"`
	User   *U             `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job imports into.
func (j importChunk[U]) Resource() string { return j.Import.Origin.Resource }

// JobName names the job for the panel's user type.
func (importChunk[U]) JobName() string { return jobName[U]("halogen.imports.chunk") }

// JobOptions runs the job once at most: a job reclaimed from a stopped
// worker fails rather than running again, and the run's complete batch step
// writes what it left, skipping the rows that it wrote.
func (importChunk[U]) JobOptions() queue.Options {
	return queue.Options{Tries: 1}
}

// Handle writes the chunk's rows.
func (j importChunk[U]) Handle(ctx context.Context) error {
	return jobError(j.Import.runChunk(ctx, j.Run, j.Chunk, users.Held(j.User)))
}
