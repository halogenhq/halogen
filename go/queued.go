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
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/log"
	"go.laravel.com/queue"
	"go.laravel.com/routing"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

const (
	queuedChunk      = 100
	maxQueuedRecords = 100_000
	// A bulk run stops between two records once it is spent, rather than meet the request's timeout halfway.
	inRequestBudget   = 20 * time.Second
	queuedRunLifetime = 24 * time.Hour
	// A change waits as long for the lock as it holds it at most.
	queuedRunsLock = 5 * time.Second
	queuedRunEvent = "halogen.queued-run"
	// The hidden context value of a queued run's job.
	queuedMarker = "halogen.queued"
)

type queuedKind string

const (
	queuedRecord queuedKind = "record"
	queuedBulk   queuedKind = "bulk"
)

// The records' keys and versions and the modal's input stay as the request froze them.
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
	// WithoutTitles keeps the records' titles from the program that started
	// the run, whose access keeps fields out.
	WithoutTitles bool `json:"withoutTitles,omitzero"`
}

func (run *queuedRun) chunks() int {
	return max(1, (len(run.Keys)+run.Chunk-1)/run.Chunk)
}

func (run *queuedRun) chunkKeys(chunk int) []string {
	start := chunk * run.Chunk

	return run.Keys[start:min(start+run.Chunk, len(run.Keys))]
}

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

func (run *queuedRun) outcomeKey(chunk int) string {
	return fmt.Sprintf("halogen.queued-run.%s.%d", run.ID, chunk)
}

type queuedOutcomes struct {
	Records []schema.RecordOutcome `json:"records"`
	Toast   *schema.Notification   `json:"toast,omitzero"`
}

func isQueued(action *bind.Action) bool {
	return action.Schema.Queued != nil && *action.Schema.Queued
}

// A job has no session, which the uploads of a modal belong to.
func queuedProblem(action *bind.Action) string {
	if isQueued(action) && slices.ContainsFunc(action.Inputs, upload.TakesUploads) {
		return "which runs on the queue, whose jobs have no session for the files that its modal uploads: drop its Queued or its file fields"
	}

	return ""
}

func (pg *resourcePages) queue(r *web.Request, action *bind.Action, kind queuedKind, keys []string, versions map[string]any) *web.Response {
	label, _, err := pg.enqueue(r, action, kind, keys, versions)
	if err != nil {
		return web.Fail(err)
	}
	NewNotification(pg.panel.trans(r, "actions.queued.started", map[string]string{"label": label})).
		Body(pg.panel.trans(r, "actions.queued.started_body", nil)).
		Status(schema.StatusInfo).
		send(r)

	return web.Back()
}

// enqueue dispatches the run's batch, which its user follows, and answers the run's label and the batch.
func (pg *resourcePages) enqueue(r *web.Request, action *bind.Action, kind queuedKind, keys []string, versions map[string]any) (string, string, error) {
	// A record run's body is its modal's input, and a bulk run's is under
	// input, beside the selection that the keys freeze.
	body, err := r.JSON[map[string]jsontext.Value]()
	if err != nil {
		return "", "", err
	}
	input := body["input"]
	if kind == queuedRecord {
		encoded, err := json.Marshal(body)
		if err != nil {
			return "", "", err
		}
		input = encoded
	}
	run := queuedRun{
		ID:           str.ULID(),
		Origin:       pg.resource.originAt(r, pg.panel),
		Action:       action.Schema.Name,
		Label:        pg.panel.actionLabel(r, action),
		SuccessTitle: action.Text(r.Context(), "successTitle", action.SuccessTitle),
		FailureTitle: action.Text(r.Context(), "failureTitle", action.FailureTitle),
		Kind:         kind,
		Keys:         keys,
		Versions:     versions,
		Input:        input,
		Chunk:        chunkOf(action, len(keys)),

		WithoutTitles: pg.resource.keptOut(r) != nil,
	}
	if kind == queuedRecord {
		run.Version = r.URL.Query().Get("version")
	}
	if parent, _, key, slug := pg.resource.parentRecord(); parent != nil {
		run.Parent, run.ParentKey, run.Nested = parent.Labels().Slug, key, slug
	}
	user := pg.panel.users.Current(r)
	chunks := make([]any, run.chunks())
	for chunk := range chunks {
		chunks[chunk] = pg.panel.jobs.runChunk(run.part(chunk), chunk, user)
	}
	batch, err := queue.NewBatch(chunks...).
		Name(run.Origin.batchName("action", run.Action)).
		AllowFailures().
		Finally(pg.panel.jobs.runFinished(run, user)).
		Dispatch(r)
	if err != nil {
		return "", "", err
	}
	if err := followRun(r, followedRun{Batch: string(batch), Label: run.Label, Records: int64(len(keys))}); err != nil {
		return "", "", err
	}
	started := startedRun{Run: run.ID, Owner: run.Origin.Owner, Workplace: run.Origin.workplace(), Action: run.Action}
	if err := cache.Put(r, startedRunKey(string(batch)), started, queuedRunLifetime); err != nil {
		return "", "", err
	}

	return run.Label, string(batch), nil
}

// startedRun is what a program that started a run reads of it by its batch, as the user who started it, in the panel
// and the tenant where it started.
type startedRun struct {
	Run       string `json:"run"`
	Owner     string `json:"owner"`
	Workplace string `json:"workplace"`
	Action    string `json:"action"`
}

// The panel and the tenant where a run started.
func (o origin) workplace() string {
	return o.Panel + "|" + o.Tenant + "|" + o.TenantKey
}

func startedRunKey(batch string) string {
	return names.CacheKey("halogen.queued-run.started", batch)
}

// The records' outcomes of a run that ended, for the program that started it.
func endedRunKey(run string) string {
	return names.CacheKey("halogen.queued-run.ended", run)
}

// programRun is where a run stands, as a program reads it.
type programRun struct {
	ID       string                 `json:"id"`
	Action   string                 `json:"action"`
	Status   string                 `json:"status"`
	Progress int                    `json:"progress"`
	Records  []schema.RecordOutcome `json:"records,omitzero"`
}

// findRun answers the run of the batch id that the request's user started in the request's panel and tenant, and
// false for any other.
func (p *panel) findRun(r *web.Request, id string) (programRun, bool, error) {
	started, ok, err := cache.Get[startedRun](r, startedRunKey(id))
	if err != nil || !ok {
		return programRun{}, false, err
	}
	if started.Owner != auth.ID(r) || started.Workplace != originOf(r, p, "").workplace() {
		return programRun{}, false, nil
	}
	records, ended, err := cache.Get[[]schema.RecordOutcome](r, endedRunKey(started.Run))
	if err != nil {
		return programRun{}, false, err
	}
	batch, found, err := queue.FindBatch(r, queue.BatchID(id))
	if err != nil {
		return programRun{}, false, err
	}
	cancelled := found && batch.CancelledAt != nil
	state := programRun{ID: id, Action: started.Action, Status: "finished", Progress: 100}
	switch {
	case ended || !found:
		if cancelled {
			state.Status = "cancelled"
		}
		state.Records = records
	case cancelled:
		state.Status, state.Progress = "cancelled", batch.Progress()
	default:
		state.Status, state.Progress = "queued", batch.Progress()
	}

	return state, true, nil
}

// Collections and atomic actions need the entire selection in one transaction.
func chunkOf(action *bind.Action, records int) int {
	if action.Atomic || action.HandleCollection != nil {
		return max(records, 1)
	}

	return queuedChunk
}

func (pg *resourcePages) placeManaged(r *web.Request, mp *managed) {
	mp.resource.placeTransfers(origin{Resource: pg.resource.Labels().Slug, Record: r.PathValue("record"), Relation: r.PathValue("relation")})
}

func (p *panel) actionLabel(ctx context.Context, action *bind.Action) string {
	if action.LabelFunc != nil {
		return action.LabelFunc(ctx)
	}
	if action.LabelKey != "" {
		return p.trans(ctx, action.LabelKey, action.LabelReplace)
	}

	return action.Schema.Label
}

func (run *queuedRun) runChunk(ctx context.Context, chunk int, user auth.Authenticatable) error {
	pg, req, err := reachRun(ctx, run, user)
	if err != nil {
		return jobError(err)
	}
	gathered, tell := gather(req)
	defer tell()
	outcomes, err := pg.runQueued(req.WithContext(gathered), run)
	if err != nil {
		return jobError(err)
	}
	if err := cache.Put(req, run.outcomeKey(chunk), outcomes, queuedRunLifetime); err != nil {
		return err
	}
	pg.panel.progressed(req, user, string(queue.AttemptOf(ctx).Batch()))

	return nil
}

func reachRun(ctx context.Context, run *queuedRun, user auth.Authenticatable) (*resourcePages, *web.Request, error) {
	p, req, err := restoreRequest(ctx, run.Origin, user)
	if err != nil {
		return nil, nil, err
	}
	admitted, err := p.admitAgain(req, user)
	if err != nil {
		return nil, nil, err
	}
	req = req.WithContext(context.WithValue(log.WithHidden(admitted, queuedMarker, true), batchKey{}, run.ID))
	pages := &resourcePages{panel: p, resource: p.resourceBySlug(run.Origin.Resource)}
	if run.Parent != "" {
		parent := p.resourceBySlug(run.Parent)
		if parent == nil {
			return nil, nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		nested := p.nestedChild(parent, run.Nested)
		if nested == nil {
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

// The input is validated again, but the request already counted the run against the throttle.
func (pg *resourcePages) runQueued(r *web.Request, run *queuedRun) (queuedOutcomes, error) {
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
		outcomes, result, err := pg.collect(posted, trace, action, run.Keys, run.Versions, input)
		if err != nil {
			return queuedOutcomes{}, err
		}
		return queuedOutcomes{Records: outcomes, Toast: pg.queuedToast(posted, result)}, nil
	}
	if action.Atomic {
		return queuedOutcomes{Records: pg.runAtomic(posted, trace, action, run.Keys, run.Versions, input)}, nil
	}
	outcomes := queuedOutcomes{Records: make([]schema.RecordOutcome, 0, len(run.Keys))}
	for _, key := range run.Keys {
		var record any
		err := trace.write(posted, func(r *web.Request) error {
			return pg.runTransaction(r, requiresVersion(action), func(r *web.Request) (err error) {
				record, err = pg.runOn(r, action, key, run.Versions, input)
				return err
			})
		})
		outcomes.Records = append(outcomes.Records, pg.outcomeOf(posted, key, record, err))
	}

	return outcomes, nil
}

func (pg *resourcePages) runQueuedRecord(r *web.Request, run *queuedRun) (queuedOutcomes, error) {
	action, ok := pg.recordAction(run.Action)
	if !ok {
		return queuedOutcomes{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	key := run.Keys[0]
	slug := pg.resource.Labels().Slug
	var result *bind.Result
	err := func() error {
		record, err := pg.resource.find(r, key)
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
		// Stored and read later, so it holds what production shows, which APP_DEBUG doesn't change.
		if db.IsNotFound(err) {
			reason = http.StatusText(http.StatusNotFound)
		}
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

func (pg *resourcePages) queuedToast(ctx context.Context, result *bind.Result) *schema.Notification {
	if result == nil {
		return nil
	}
	if partial := pg.panel.toastOf(ctx, result); partial != nil {
		return &partial.toast
	}
	return result.Notification
}

func isDenial(err error) bool {
	denial, _ := denialOf(err)

	return denial != nil
}

func (run *queuedRun) finish(ctx context.Context, batch string, cancelled bool, user auth.Authenticatable) error {
	p, req, err := restoreRequest(ctx, run.Origin, user)
	if err != nil {
		return jobError(err)
	}
	notification, records, err := p.finishRun(req, run, cancelled)
	if err != nil {
		return err
	}
	if run.WithoutTitles {
		untitle(records)
	}
	if err := cache.Put(req, endedRunKey(run.ID), records, queuedRunLifetime); err != nil {
		return err
	}
	if err := p.notifyQueued(req, notification); err != nil {
		return err
	}
	for chunk := range run.chunks() {
		if err := cache.Forget(req, run.outcomeKey(chunk)); err != nil {
			return err
		}
	}
	p.progressed(req, user, batch)

	return nil
}

// The records of a job that didn't run, cancelled or failed, count as not attempted.
func (p *panel) finishRun(ctx context.Context, run *queuedRun, cancelled bool) (*Notification, []schema.RecordOutcome, error) {
	notRun := p.trans(ctx, "actions.queued.not_run", nil)
	if cancelled {
		notRun = p.trans(ctx, "actions.queued.cancelled", nil)
	}
	records := []schema.RecordOutcome{}
	var toast *schema.Notification
	unprocessed := 0
	for chunk := range run.chunks() {
		outcomes, ok, err := cache.Get[queuedOutcomes](ctx, run.outcomeKey(chunk))
		if err != nil {
			return nil, nil, err
		}
		if !ok {
			for _, key := range run.chunkKeys(chunk) {
				records = append(records, schema.RecordOutcome{Key: key, Outcome: schema.OutcomeNotAttempted, Reason: &notRun})
				unprocessed++
			}
			continue
		}
		records = append(records, outcomes.Records...)
		if toast == nil {
			toast = outcomes.Toast
		}
	}
	switch {
	case toast != nil:
		return &Notification{toast: *toast}, records, nil
	case run.Kind == queuedRecord && unprocessed > 0:
		return NewNotification(p.trans(ctx, "actions.queued.not_finished", map[string]string{"label": run.Label})).
			Body(notRun).
			Status(schema.StatusDanger), records, nil
	}

	return p.bulkSummary(ctx, run.Label, false, records, run.SuccessTitle, run.FailureTitle), records, nil
}

func (p *panel) progressed(ctx context.Context, user auth.Authenticatable, id string) {
	if user != nil {
		p.announceRun(ctx, user.AuthIdentifier(), id)
	}
}

// Progress is a hint, as the run's notification tells how it went, so a broadcast that fails is only reported.
func (p *panel) announceRun(ctx context.Context, key, id string) {
	if !p.broadcasting.isConnected() || key == "" || id == "" {
		return
	}
	if err := broadcast.Send(ctx, userChannel(key), queuedRunEvent, map[string]string{"id": id}); err != nil {
		laravel.Report(ctx, err)
	}
}

type queuedRunBroadcast struct{}

// BroadcastOn returns no channel: the live prop names the user's.
func (queuedRunBroadcast) BroadcastOn() []broadcast.Channel {
	return nil
}

// BroadcastAs returns the name that the event arrives under.
func (queuedRunBroadcast) BroadcastAs() string {
	return queuedRunEvent
}

type followedRun struct {
	Batch   string `json:"batch,omitzero"`
	Import  string `json:"import,omitzero"`
	Run     string `json:"run,omitzero"`
	Label   string `json:"label"`
	Records int64  `json:"records"`
	// An import's "Try again", under the panel and the tenant it started in.
	Retry string `json:"retry,omitzero"`
}

func (f followedRun) id() string {
	if f.Import != "" {
		return f.Import
	}

	return f.Batch
}

func queuedRunsKey(user string) string {
	return names.CacheKey("halogen.queued-runs", user)
}

// An import that its user tries again before a page showed that it stopped is followed already.
func followRun(ctx context.Context, run followedRun) error {
	return changeRuns(ctx, queuedRunsKey(auth.ID(ctx)), func(_ context.Context, runs []followedRun) ([]followedRun, error) {
		return append(slices.DeleteFunc(runs, func(followed followedRun) bool { return followed.id() == run.id() }), run), nil
	})
}

// The lock keeps the runs that two tabs start at once.
func changeRuns(ctx context.Context, key string, change func(context.Context, []followedRun) ([]followedRun, error)) error {
	locked := cache.Lock(key+":lock", queuedRunsLock).BlockRun(ctx, queuedRunsLock, func(ctx context.Context) error {
		runs, _, err := cache.Get[[]followedRun](ctx, key)
		if err != nil {
			return err
		}
		if runs, err = change(ctx, runs); err != nil {
			return err
		}
		if len(runs) == 0 {
			return cache.Forget(ctx, key)
		}
		return cache.Put(ctx, key, runs, queuedRunLifetime)
	})

	return locked
}

type runState struct {
	progress                    int
	finished, cancelled, failed bool
}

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
		failed:    info.Status == workflow.Failed,
	}
	if f.Records > 0 && !state.finished {
		state.progress = int(min(done*100/f.Records, 100))
	}

	return state, true, nil
}

// A run that ended shows once, after which it is no longer followed. It is read under the lock, so that one which its
// user tries again meanwhile stays.
func (p *panel) queuedRuns(ctx context.Context, user, base string) ([]schema.QueuedRun, error) {
	key := queuedRunsKey(user)
	shown := []schema.QueuedRun{}
	if followed, err := cache.Has(ctx, key); err != nil || !followed {
		return shown, err
	}
	err := changeRuns(ctx, key, func(ctx context.Context, runs []followedRun) ([]followedRun, error) {
		var going []followedRun
		for _, run := range runs {
			state, ok, err := run.state(ctx)
			if err != nil {
				return nil, err
			}
			if !ok {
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
				RetryURL:    retryURL(run, state),
			})
			if !state.finished && !state.cancelled {
				going = append(going, run)
			}
		}
		return going, nil
	})

	return shown, err
}

func retryURL(run followedRun, state runState) *string {
	if !state.failed || run.Retry == "" {
		return nil
	}

	return &run.Retry
}

// A panel with tenants cancels a run under a tenant, so a page outside them shows none.
func (p *panel) shareQueuedRuns(props inertia.Props, user, base string) {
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

// The router takes /queued-runs/{run} and /{tenant}/database-notifications as equally specific.
func (p *panel) queuedRunRoutes(route *routing.Router) {
	route.Delete("/queued-runs/{run}", p.cancelQueuedRun).Name("queued-runs.destroy")
}

func (p *panel) cancelQueuedRun(r *web.Request) *web.Response {
	id := r.PathValue("run")
	followed, _, err := cache.Get[[]followedRun](r, queuedRunsKey(auth.ID(r)))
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

func (r *resource) queuedActions() []string {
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
