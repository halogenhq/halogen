package halogen

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"net/url"
	"slices"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/cache"
	"go.laravel.com/inertia"
	"go.laravel.com/log"
	"go.laravel.com/queue"
	"go.laravel.com/routing"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// The bounds of a queued action's run.
const (
	// queuedChunk is how many records each job of a queued bulk run runs on.
	queuedChunk = 100
	// maxQueuedRecords is how many records a queued bulk run takes at most,
	// in place of the table's MaxSelectableRecords.
	maxQueuedRecords = 100_000
	// inRequestBudget is how long a bulk run during the request runs on its
	// records: it stops between two records once it is spent, rather than
	// meet the request's timeout halfway, and its toast tells what it didn't
	// get to.
	inRequestBudget = 20 * time.Second
	// queuedRunLifetime is how long the cache keeps a run's outcomes, the
	// user's runs and an import's progress.
	queuedRunLifetime = 24 * time.Hour
	// queuedRunsLock is how long a change to a user's runs holds their lock
	// at most, and waits for it.
	queuedRunsLock = 5 * time.Second
	// queuedRunEvent is the event that tells the user's pages that one of
	// their runs went on.
	queuedRunEvent = "halogen.queued-run"
	// queuedMarker is the hidden context value of a queued run's job.
	queuedMarker = "halogen.queued"
)

// queuedKind is what a queued run runs on.
type queuedKind string

// The kinds of queued runs.
const (
	queuedRecord queuedKind = "record"
	queuedBulk   queuedKind = "bulk"
)

// queuedRun is a run of a queued action, as the request froze it: the
// records' route keys and the versions that the list showed, the modal's
// input as the request sent it, and where it started. A nested resource's
// run names its parent resource and record and its own slug, unbound, and a
// relation manager's its owner in its origin.
type queuedRun struct {
	ID        string `json:"id"`
	Origin    origin `json:"origin"`
	Parent    string `json:"parent,omitzero"`
	ParentKey string `json:"parentKey,omitzero"`
	Nested    string `json:"nested,omitzero"`
	Action    string `json:"action"`
	Label     string `json:"label"`
	// SuccessTitle and FailureTitle are the action's own titles of a bulk
	// run's toast, which the run's last job words.
	SuccessTitle string         `json:"successTitle,omitzero"`
	FailureTitle string         `json:"failureTitle,omitzero"`
	Kind         queuedKind     `json:"kind"`
	Keys         []string       `json:"keys"`
	Versions     map[string]any `json:"versions,omitzero"`
	Version      string         `json:"version,omitzero"`
	Input        jsontext.Value `json:"input,omitzero"`
	Chunk        int            `json:"chunk"`
}

// batchName names the run's batch: halogen.action.{resource}.{action}, or
// halogen.action.{resource}.{relation}.{action} for a relation manager's.
func (run *queuedRun) batchName() string {
	name := "halogen.action." + run.Origin.Resource
	if run.Origin.Relation != "" {
		name += "." + run.Origin.Relation
	}

	return name + "." + run.Action
}

// chunks returns how many jobs the run takes.
func (run *queuedRun) chunks() int {
	return max(1, (len(run.Keys)+run.Chunk-1)/run.Chunk)
}

// chunkKeys returns the keys of the job chunk.
func (run *queuedRun) chunkKeys(chunk int) []string {
	start := chunk * run.Chunk

	return run.Keys[start:min(start+run.Chunk, len(run.Keys))]
}

// part returns the part of the run that the job chunk runs.
func (run queuedRun) part(chunk int) queuedRun {
	run.Keys = run.chunkKeys(chunk)
	if len(run.Versions) > 0 {
		versions := make(map[string]any, len(run.Keys))
		for _, key := range run.Keys {
			if version, ok := run.Versions[key]; ok {
				versions[key] = version
			}
		}
		run.Versions = versions
	}

	return run
}

// outcomeKey is the cache key of what the job chunk did.
func (run *queuedRun) outcomeKey(chunk int) string {
	return fmt.Sprintf("halogen.queued-run.%s.%d", run.ID, chunk)
}

// queuedOutcomes is what a job of a queued run did: its outcome on each of
// its records, and a record run's own toast.
type queuedOutcomes struct {
	Records []schema.RecordOutcome `json:"records"`
	Toast   *schema.Notification   `json:"toast,omitzero"`
}

// isQueued reports whether action runs on the queue.
func isQueued(action *bind.Action) bool {
	return action.Schema.Queued != nil && *action.Schema.Queued
}

// queuedProblem returns why action can't run on the queue in place, or "".
// A job has no session, which the uploads of a modal belong to.
func queuedProblem(action *bind.Action) string {
	if isQueued(action) && slices.ContainsFunc(action.Inputs, upload.TakesUploads) {
		return "which runs on the queue, whose jobs have no session for the files that its modal uploads: drop its Queued or its file fields"
	}

	return ""
}

// queue runs a queued action, once the user may run it and its input is
// valid: it freezes the run, queues a batch of a job per 100 of its records,
// or one job for a collection or an atomic action, in one
// transaction, follows the run among the user's, and goes back at once with
// a toast that says so.
func (pg *resourcePages[U]) queue(r *web.Request, action *bind.Action, kind queuedKind, keys []string, versions map[string]any) *web.Response {
	located, ok := pg.resource.(interface {
		originAt(req *web.Request, p *Panel[U]) origin
	})
	if !ok {
		return web.Fail(fmt.Errorf("halogen: the %s resource's %s action runs on the queue, which only a Resource's action does", pg.resource.Labels().Slug, action.Schema.Name))
	}
	// A record run's body is its modal's input, and a bulk run's is under
	// input, beside the selection that the keys freeze.
	body, err := r.JSON[map[string]jsontext.Value]()
	if err != nil {
		return web.Fail(err)
	}
	input := body["input"]
	if kind == queuedRecord {
		encoded, err := json.Marshal(body)
		if err != nil {
			return web.Fail(err)
		}
		input = encoded
	}
	run := queuedRun{
		ID:           str.ULID(),
		Origin:       located.originAt(r, pg.panel),
		Action:       action.Schema.Name,
		Label:        pg.panel.actionLabel(r, action),
		SuccessTitle: action.SuccessTitle,
		FailureTitle: action.FailureTitle,
		Kind:         kind,
		Keys:         keys,
		Versions:     versions,
		Input:        input,
		Chunk:        chunkOf(action, len(keys)),
	}
	if kind == queuedRecord {
		run.Version = r.URL.Query().Get("version")
	}
	if nested, ok := pg.resource.(interface {
		parentRecord() (AnyResource, any, string, string)
	}); ok {
		if parent, _, key, slug := nested.parentRecord(); parent != nil {
			run.Parent, run.ParentKey, run.Nested = parent.Labels().Slug, key, slug
		}
	}
	user := auth.User[U](r)
	jobs := make([]any, run.chunks())
	for chunk := range jobs {
		jobs[chunk] = queuedRunChunk[U]{Run: run.part(chunk), Chunk: chunk, User: user}
	}
	batch, err := queue.NewBatch(jobs...).
		Name(run.batchName()).
		AllowFailures().
		Finally(queuedRunFinished[U]{Run: run, User: user}).
		Dispatch(r)
	if err != nil {
		return web.Fail(err)
	}
	if err := followRun(r, followedRun{Batch: string(batch), Label: run.Label, Records: int64(len(keys))}); err != nil {
		return web.Fail(err)
	}
	NewNotification(pg.panel.trans(r, "actions.queued.started", map[string]string{"label": run.Label})).
		Body(pg.panel.trans(r, "actions.queued.started_body", nil)).
		Status(schema.StatusInfo).
		send(r)

	return web.Back()
}

// Collections and atomic actions need the entire selection in one transaction.
func chunkOf(action *bind.Action, records int) int {
	if action.Atomic || action.HandleCollection != nil {
		return max(records, 1)
	}

	return queuedChunk
}

// placeManaged records where mp sits, the relation manager of the request's
// record of pg's resource, which a queued run of its action starts from.
func (pg *resourcePages[U]) placeManaged(r *web.Request, mp *managed[U]) {
	if placed, ok := mp.resource.(interface{ placeTransfers(at origin) }); ok {
		placed.placeTransfers(origin{Resource: pg.resource.Labels().Slug, Record: r.PathValue("record"), Relation: r.PathValue("relation")})
	}
}

// actionLabel returns action's label in the request's words.
func (p *Panel[U]) actionLabel(ctx context.Context, action *bind.Action) string {
	if action.LabelFunc != nil {
		return action.LabelFunc(ctx)
	}
	if action.LabelKey != "" {
		return p.trans(ctx, action.LabelKey, action.LabelReplace)
	}

	return action.Schema.Label
}

// queuedRunChunk is the job that runs a queued run on a chunk of its
// records.
type queuedRunChunk[U auth.Authenticatable] struct {
	Run   queuedRun `json:"run"`
	Chunk int       `json:"chunk"`
	User  *U        `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the run started on.
func (j queuedRunChunk[U]) Resource() string { return j.Run.Origin.Resource }

// JobName names the job for the panel's user type.
func (queuedRunChunk[U]) JobName() string { return "halogen.actions.queued:" + userTypeName[U]() }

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
	pg, req, err := reachRun(ctx, &j.Run, j.User)
	if err != nil {
		return jobError(err)
	}
	outcomes, err := pg.runQueued(req, &j.Run)
	if err != nil {
		return jobError(err)
	}
	if err := cache.Put(req, j.Run.outcomeKey(j.Chunk), outcomes, queuedRunLifetime); err != nil {
		return err
	}
	pg.panel.progressed(req, j.User, string(queue.AttemptOf(ctx).Batch()))

	return nil
}

// reachRun returns the pages of the run's resource and a request on ctx as
// the one that queued it had them, once the panel admits user still and they
// may still access the tenant: a nested resource bound under its parent
// record and a relation manager to its owner record again.
func reachRun[U auth.Authenticatable](ctx context.Context, run *queuedRun, user *U) (*resourcePages[U], *web.Request, error) {
	p, req, err := restoreRequest(ctx, run.Origin, user)
	if err != nil {
		return nil, nil, err
	}
	admitted, err := p.admitAgain(req, user)
	if err != nil {
		return nil, nil, err
	}
	req = req.WithContext(context.WithValue(log.WithHidden(admitted, queuedMarker, true), batchKey{}, run.ID))
	pages := &resourcePages[U]{panel: p, resource: p.resourceBySlug(run.Origin.Resource)}
	if run.Parent != "" {
		parent := p.resourceBySlug(run.Parent)
		if parent == nil {
			return nil, nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		nested, ok := p.nestedChild(parent, run.Nested).(nestedResource)
		if !ok {
			return nil, nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		if pages.resource, err = nested.nestUnder(req, p.base(req), run.ParentKey); err != nil {
			return nil, nil, err
		}
	}
	if pages.resource == nil {
		return nil, nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if run.Origin.Relation != "" {
		mp, err := pages.bindManagerNamed(req, run.Origin.Relation, recordEdit)
		if err != nil {
			return nil, nil, err
		}
		pages = mp.resourcePages
	}

	return pages, req, nil
}

// runQueued runs run's action on run's records, with the modal's input
// validated again, as a run during the request does but for its throttle,
// which the request counted, and its time budget.
func (pg *resourcePages[U]) runQueued(r *web.Request, run *queuedRun) (queuedOutcomes, error) {
	body := run.Input
	if run.Kind == queuedBulk && len(body) > 0 {
		encoded, err := json.Marshal(map[string]jsontext.Value{"input": body})
		if err != nil {
			return queuedOutcomes{}, err
		}
		body = encoded
	}
	if len(body) == 0 {
		body = jsontext.Value("{}")
	}
	target := "/"
	if run.Version != "" {
		target += "?" + url.Values{"version": {run.Version}}.Encode()
	}
	request, err := http.NewRequestWithContext(r.Context(), http.MethodPost, target, bytes.NewReader(body))
	if err != nil {
		return queuedOutcomes{}, err
	}
	request.Header.Set("Content-Type", "application/json")
	posted := builtRequest(request)
	posted.SetPathValue("tenant", r.PathValue("tenant"))
	posted.SetPathValue("record", r.PathValue("record"))
	if run.Kind == queuedRecord {
		return pg.runQueuedRecord(posted, run)
	}
	action, ok := findAction(pg.placed(placeToolbar), run.Action)
	if !ok || action.Kind != bind.ActionBulk {
		return queuedOutcomes{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	input, err := pg.prepare(posted, action)
	if err != nil {
		return queuedOutcomes{}, err
	}
	trace := newTrace(pg.resource, action.Schema.Name)
	if action.HandleCollection != nil {
		outcome, result, err := pg.collect(posted, trace, action, run.Keys, run.Versions, input)
		if err != nil {
			return queuedOutcomes{}, err
		}
		return queuedOutcomes{Records: outcome.Records, Toast: pg.queuedToast(posted, result)}, nil
	}
	if action.Atomic {
		return queuedOutcomes{Records: pg.runAtomic(posted, trace, action, run.Keys, run.Versions, input)}, nil
	}
	outcomes := queuedOutcomes{Records: make([]schema.RecordOutcome, 0, len(run.Keys))}
	for _, key := range run.Keys {
		err := trace.write(posted, func(r *web.Request) error {
			return pg.runTransaction(r, requiresVersion(action), func(r *web.Request) error {
				return pg.runOn(r, action, key, run.Versions, input)
			})
		})
		outcomes.Records = append(outcomes.Records, pg.outcomeOf(posted, key, err))
	}

	return outcomes, nil
}

// runQueuedRecord runs a queued record action on its record, which a
// denial, a missing record, a stale version or invalid input fails with
// the reason, and its toast. Its run dispatches ActionRan, as a run during
// the request does.
func (pg *resourcePages[U]) runQueuedRecord(r *web.Request, run *queuedRun) (queuedOutcomes, error) {
	action, ok := pg.recordAction(run.Action)
	if !ok {
		return queuedOutcomes{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	key := run.Keys[0]
	slug := pg.resource.Labels().Slug
	var result *bind.Result
	err := func() error {
		record, err := pg.resource.Find(r, key)
		if err != nil {
			return err
		}
		if err := pg.offers(r, action, record); err != nil {
			return err
		}
		input, err := pg.prepare(r, action)
		if err != nil {
			return err
		}
		return pg.runTransaction(r, requiresVersion(action), func(r *web.Request) error {
			current, err := pg.current(r, action, record, r.URL.Query())
			if err != nil {
				return err
			}
			before := snapshotOf(pg.resource, current)
			if result, err = action.Handle(r, current, input); err != nil {
				return err
			}
			return before.dispatch(r, current, slug, key, action.Schema.Name, "")
		})
	}()
	outcome := schema.RecordOutcome{Key: key, Outcome: schema.OutcomeSucceeded}
	var toast *schema.Notification
	switch status := web.StatusOf(err); {
	case err == nil:
		toast = pg.queuedToast(r, result)
	case status >= 400 && status < 500, isDenial(err):
		reason := web.PublicMessage(r, err)
		if denial, _ := denialOf(err); denial != nil {
			if message, ok := denialMessage(denial); ok {
				reason = message
			}
		}
		outcome.Outcome, outcome.Reason = schema.OutcomeFailed, &reason
		toast = &NewNotification(reason).Status(schema.StatusDanger).toast
	default:
		return queuedOutcomes{}, err
	}

	return queuedOutcomes{Records: []schema.RecordOutcome{outcome}, Toast: toast}, nil
}

func (pg *resourcePages[U]) queuedToast(ctx context.Context, result *bind.Result) *schema.Notification {
	if result == nil {
		return nil
	}
	if partial := pg.panel.toastOf(ctx, result); partial != nil {
		return &partial.toast
	}
	return result.Notification
}

// isDenial reports whether err is a policy's denial.
func isDenial(err error) bool {
	denial, _ := denialOf(err)

	return denial != nil
}

// queuedRunFinished is the callback of a queued run's batch, once each of
// its jobs has run, or the user cancelled it. A callback runs once, and the
// queue only logs its error, so it queues queuedRunFinish, which the queue
// runs again when it fails.
type queuedRunFinished[U auth.Authenticatable] struct {
	Run  queuedRun `json:"run"`
	User *U        `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the run started on.
func (j queuedRunFinished[U]) Resource() string { return j.Run.Origin.Resource }

// JobName names the callback for the panel's user type.
func (queuedRunFinished[U]) JobName() string {
	return "halogen.actions.queued.finished:" + userTypeName[U]()
}

// Finally queues the job that tells the user how the run went.
func (j queuedRunFinished[U]) Finally(ctx context.Context, batch *queue.Batch) error {
	_, err := queue.Dispatch(ctx, queuedRunFinish[U]{Run: j.Run, Batch: string(batch.ID), Cancelled: batch.Cancelled(), User: j.User})

	return err
}

// queuedRunFinish is the job that tells the user how a queued run went, in
// a database notification, once its batch has run.
type queuedRunFinish[U auth.Authenticatable] struct {
	Run       queuedRun `json:"run"`
	Batch     string    `json:"batch"`
	Cancelled bool      `json:"cancelled,omitzero"`
	User      *U        `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the run started on.
func (j queuedRunFinish[U]) Resource() string { return j.Run.Origin.Resource }

// JobName names the job for the panel's user type.
func (queuedRunFinish[U]) JobName() string {
	return "halogen.actions.queued.finish:" + userTypeName[U]()
}

// JobOptions retries the job.
func (queuedRunFinish[U]) JobOptions() queue.Options {
	return queue.Options{Tries: finishTries, Backoff: []time.Duration{finishBackoff}}
}

// Handle sends the run's notification, in the words of the request that
// queued it, whether the panel still admits the user or not, then forgets
// what its jobs did.
func (j queuedRunFinish[U]) Handle(ctx context.Context) error {
	p, req, err := restoreRequest(ctx, j.Run.Origin, j.User)
	if err != nil {
		return jobError(err)
	}
	notification, err := p.finishRun(req, &j.Run, j.Cancelled)
	if err != nil {
		return err
	}
	if err := p.notifyQueued(req, notification); err != nil {
		return err
	}
	for chunk := range j.Run.chunks() {
		if err := cache.Forget(req, j.Run.outcomeKey(chunk)); err != nil {
			return err
		}
	}
	p.progressed(req, j.User, j.Batch)

	return nil
}

// finishRun returns the notification that sums run up once its batch has
// run: a record run's own toast, or a bulk run's count of what it did with
// its records, grouped by reason, as a run during the request words it.
// The records of a job that didn't run, because the user cancelled the run
// or the job failed, weren't attempted.
func (p *Panel[U]) finishRun(ctx context.Context, run *queuedRun, cancelled bool) (*Notification, error) {
	notRun := p.trans(ctx, "actions.queued.not_run", nil)
	if cancelled {
		notRun = p.trans(ctx, "actions.queued.cancelled", nil)
	}
	outcome := schema.BulkOutcome{Records: []schema.RecordOutcome{}}
	var toast *schema.Notification
	unprocessed := 0
	for chunk := range run.chunks() {
		outcomes, ok, err := cache.Get[queuedOutcomes](ctx, run.outcomeKey(chunk))
		if err != nil {
			return nil, err
		}
		if !ok {
			for _, key := range run.chunkKeys(chunk) {
				outcome.Records = append(outcome.Records, schema.RecordOutcome{Key: key, Outcome: schema.OutcomeNotAttempted, Reason: &notRun})
				unprocessed++
			}
			continue
		}
		outcome.Records = append(outcome.Records, outcomes.Records...)
		if toast == nil {
			toast = outcomes.Toast
		}
	}
	switch {
	case toast != nil:
		return &Notification{toast: *toast}, nil
	case run.Kind == queuedRecord && unprocessed > 0:
		return NewNotification(p.trans(ctx, "actions.queued.not_finished", map[string]string{"label": run.Label})).
			Body(notRun).
			Status(schema.StatusDanger), nil
	}

	return p.bulkSummary(ctx, run.Label, false, outcome, run.SuccessTitle, run.FailureTitle), nil
}

// progressed tells the pages of user that the run whose ID is id, a queued
// run's batch or an import, went on, as announceRun does.
func (p *Panel[U]) progressed(ctx context.Context, user *U, id string) {
	if user != nil {
		p.announceRun(ctx, (*user).AuthIdentifier(), id)
	}
}

// announceRun tells the pages of the user whose key is key that the run
// whose ID is id went on, in a panel that broadcasts, so that their
// queuedRuns prop reloads. Progress is a hint: the run's notification tells
// how it went, so a broadcast that fails only reports.
func (p *Panel[U]) announceRun(ctx context.Context, key, id string) {
	if !p.broadcasting.isConnected() || key == "" || id == "" {
		return
	}
	if err := broadcast.Send(ctx, userChannel(key), queuedRunEvent, map[string]string{"id": id}); err != nil {
		laravel.Report(ctx, err)
	}
}

// queuedRunBroadcast is the event that one of the user's runs went on,
// which reloads their queuedRuns prop.
type queuedRunBroadcast struct{}

// BroadcastOn returns no channel: the live prop names the user's.
func (queuedRunBroadcast) BroadcastOn() []broadcast.Channel {
	return nil
}

// BroadcastAs returns the name that the event arrives under.
func (queuedRunBroadcast) BroadcastAs() string {
	return queuedRunEvent
}

// followedRun is a run of a user's that the queuedRuns prop shows: a queued
// action's batch, or an import and the workflow's run that writes it.
type followedRun struct {
	Batch   string `json:"batch,omitzero"`
	Import  string `json:"import,omitzero"`
	Run     string `json:"run,omitzero"`
	Label   string `json:"label"`
	Records int64  `json:"records"`
}

// id returns the run's ID on the wire: its batch's, or its import's.
func (f followedRun) id() string {
	if f.Import != "" {
		return f.Import
	}

	return f.Batch
}

// queuedRunsKey is the cache key of the runs of the user whose files'
// directory is owner.
func queuedRunsKey(owner string) string {
	return "halogen.queued-runs." + owner
}

// followRun follows run among the runs of the user on ctx.
func followRun(ctx context.Context, run followedRun) error {
	return changeRuns(ctx, queuedRunsKey(files.Owner(auth.ID(ctx))), func(runs []followedRun) []followedRun {
		return append(runs, run)
	})
}

// changeRuns changes the runs that the cache keeps under key with change,
// behind a lock, so that the runs that two tabs start at once, or that a
// page stops following while another starts one, are all kept.
func changeRuns(ctx context.Context, key string, change func([]followedRun) []followedRun) error {
	locked := cache.Lock(key+":lock", queuedRunsLock).BlockRun(ctx, queuedRunsLock, func(ctx context.Context) error {
		runs, _, err := cache.Get[[]followedRun](ctx, key)
		if err != nil {
			return err
		}
		if runs = change(runs); len(runs) == 0 {
			return cache.Forget(ctx, key)
		}
		return cache.Put(ctx, key, runs, queuedRunLifetime)
	})

	return locked
}

// runState is how far a followed run has gone.
type runState struct {
	progress            int
	finished, cancelled bool
}

// state returns how far the run has gone, and false once its batch or its
// import's run is gone.
func (f followedRun) state(ctx context.Context) (runState, bool, error) {
	if f.Import == "" {
		batch, ok, err := queue.FindBatch(ctx, queue.BatchID(f.Batch))
		if err != nil || !ok {
			return runState{}, false, err
		}
		return runState{progress: batch.Progress(), finished: batch.Finished(), cancelled: batch.Cancelled()}, true, nil
	}
	info, ok, err := workflow.Find(ctx, workflow.RunID(f.Run))
	if err != nil || !ok {
		return runState{}, false, err
	}
	done, _, err := cache.Get[int64](ctx, importProgressKey(f.Import))
	if err != nil {
		return runState{}, false, err
	}
	state := runState{
		progress: 100,
		finished: info.Status == workflow.Completed,
		// A run that failed stopped as a cancelled one did, which its
		// notification says.
		cancelled: info.Status == workflow.Cancelled || info.Status == workflow.Failed,
	}
	if f.Records > 0 && !state.finished {
		state.progress = int(min(done*100/f.Records, 100))
	}

	return state, true, nil
}

// queuedRuns returns the runs of the user whose key is user that go on, with
// their progress, and those that ended since the last time, once, after
// which they are no longer followed. Each cancels at its URL under base,
// the path that the page reaches the panel's routes by.
func (p *Panel[U]) queuedRuns(ctx context.Context, user, base string) ([]schema.QueuedRun, error) {
	key := queuedRunsKey(files.Owner(user))
	followed, _, err := cache.Get[[]followedRun](ctx, key)
	if err != nil {
		return nil, err
	}
	shown := []schema.QueuedRun{}
	over := map[string]bool{}
	for _, run := range followed {
		state, ok, err := run.state(ctx)
		if err != nil {
			return nil, err
		}
		if !ok {
			over[run.id()] = true
			continue
		}
		shown = append(shown, schema.QueuedRun{
			CancelURL:   urls.To(ctx, base+"/queued-runs/"+url.PathEscape(run.id())),
			ID:          run.id(),
			IsCancelled: state.cancelled,
			IsFinished:  state.finished,
			Label:       run.Label,
			Progress:    state.progress,
			Records:     run.Records,
		})
		if state.finished || state.cancelled {
			over[run.id()] = true
		}
	}
	// Only the runs read here as over go, and a run followed since stays.
	if len(over) > 0 {
		err := changeRuns(ctx, key, func(runs []followedRun) []followedRun {
			return slices.DeleteFunc(runs, func(run followedRun) bool { return over[run.id()] })
		})
		if err != nil {
			return nil, err
		}
	}

	return shown, nil
}

// shareQueuedRuns shares the queuedRuns of the member whose key is user, on
// a page under base, which each job of their runs reloads in a panel that
// broadcasts. A panel with tenants cancels a run under a tenant, so a page
// outside them, such as the verification prompt, whose base is "", shows
// none.
func (p *Panel[U]) shareQueuedRuns(props inertia.Props, user, base string) {
	if base == "" {
		return
	}
	runs := inertia.Lazy(func(ctx context.Context) ([]schema.QueuedRun, error) {
		return p.queuedRuns(ctx, user, base)
	})
	if p.broadcasting.isConnected() {
		runs.LiveOn(userChannel(user), queuedRunBroadcast{})
	}
	props["queuedRuns"] = runs
}

// queuedRunRoutes registers DELETE queued-runs/{run}, which cancels one of
// the user's runs, as the queuedRuns prop links it. A panel with tenants
// registers it under {tenant}, as its notifications: the router takes
// /queued-runs/{run} and /{tenant}/database-notifications as equally
// specific.
func (p *Panel[U]) queuedRunRoutes(route *routing.Router) {
	route.Delete("/queued-runs/{run}", p.cancelQueuedRun).Name("queued-runs.destroy")
}

// cancelQueuedRun cancels the user's run whose ID is the path's run, then
// goes back: a queued action's jobs that haven't started are skipped, and
// an import's run stops before its next chunk. A run that isn't one of the
// user's runs is a 404.
func (p *Panel[U]) cancelQueuedRun(r *web.Request) *web.Response {
	id := r.PathValue("run")
	followed, _, err := cache.Get[[]followedRun](r, queuedRunsKey(files.Owner(auth.ID(r))))
	if err != nil {
		return web.Fail(err)
	}
	at := slices.IndexFunc(followed, func(run followedRun) bool { return run.id() == id })
	if at < 0 {
		return web.Abort(http.StatusNotFound)
	}
	run := followed[at]
	if run.Import != "" {
		_, err = workflow.Cancel(r, workflow.RunID(run.Run), "its user cancelled it")
	} else {
		err = queue.CancelBatch(r, queue.BatchID(run.Batch))
	}
	if err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

// queuedActions returns the resource's actions that run on the queue, which
// tell their user how they went in a database notification.
func (r *Resource[M, U]) queuedActions() []string {
	var names []string
	for place := range places {
		for _, action := range bind.Actions(r.actions.bound[place]) {
			if isQueued(action) && !slices.Contains(names, action.Schema.Name) {
				names = append(names, action.Schema.Name)
			}
		}
	}

	return names
}
