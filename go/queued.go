package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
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
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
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
	// An action of a resource's header, on no record.
	queuedRecordLess queuedKind = "recordLess"
	// An action of a page's header, on no record: the origin's resource is the page's path.
	queuedPage queuedKind = "page"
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
	// NamesViewed keeps the title of each record that the user may not view
	// from that program.
	NamesViewed bool `json:"namesViewed,omitzero"`
	// Queue and Timeout are the action's, which each job takes as its own: its
	// timeout in nanoseconds, as a time.Duration counts them, since JSON has no
	// duration type.
	Queue   string `json:"queue,omitzero"`
	Timeout int64  `json:"timeout,omitzero"`
	// Lock is what a run without overlapping holds until its batch ends.
	Lock *heldLock `json:"lock,omitzero"`
}

type heldLock struct {
	Name  string `json:"name"`
	Owner string `json:"owner"`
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
	// Running is the key of the record that a job which hasn't ended, or was killed, runs on.
	Running string `json:"running,omitzero"`
	// settled is whether Records tell what the job wrote, though it ran out of time.
	settled bool
	// together is whether the job began to write its records in one transaction.
	together bool
}

// isTimedOut reports whether the worker stopped the job of ctx at its timeout.
func isTimedOut(ctx context.Context) bool {
	_, timedOut := errors.AsType[*queue.TimeoutError](context.Cause(ctx))

	return timedOut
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

func (pg *resourcePages) queue(r *web.Request, run actionRun, kind queuedKind, keys []string) *web.Response {
	label, _, err := pg.enqueue(r, run, kind, keys, "")

	return pg.queued(r, label, err, web.Back())
}

// queueAlone queues the run of an action on no record of a resource's or a page's header.
func (pg *resourcePages) queueAlone(r *web.Request, run actionRun, place runPlace) *web.Response {
	label, _, err := pg.enqueue(r, run, place.queued, nil, place.page)
	back := web.Back()
	if page, ok := pg.ownPage(r, place); ok {
		back = web.Redirect(page)
	}

	return pg.queued(r, label, err, back)
}

// A run that another run of its action holds back is refused in a toast, on the page that back leads to.
func (pg *resourcePages) queued(r *web.Request, label string, err error, back *web.Response) *web.Response {
	switch {
	case err == nil:
		NewNotification(pg.panel.trans(r, "actions.queued.started", map[string]string{"label": label})).
			Body(pg.panel.trans(r, "actions.queued.started_body", nil)).
			Status(schema.StatusInfo).
			send(r)
	case web.StatusOf(err) == http.StatusConflict:
		NewNotification(web.PublicMessage(r, err)).Status(schema.StatusWarning).send(r)
	default:
		return web.Fail(err)
	}

	return back
}

// enqueue dispatches the run's batch, which its user follows, and answers the run's label and the batch. A page's run
// names the page's path, and runs on no resource.
func (pg *resourcePages) enqueue(r *web.Request, asked actionRun, kind queuedKind, keys []string, page string) (string, string, error) {
	action := asked.action
	input, err := json.Marshal(asked.values)
	if err != nil {
		return "", "", err
	}
	run := queuedRun{
		ID:           str.ULID(),
		Origin:       originOf(r, pg.panel, page),
		Action:       action.Schema.Name,
		Label:        pg.panel.actionLabel(r, action),
		SuccessTitle: action.Text(r.Context(), "successTitle", action.SuccessTitle),
		FailureTitle: action.Text(r.Context(), "failureTitle", action.FailureTitle),
		Kind:         kind,
		Keys:         keys,
		Versions:     asked.versions,
		Input:        input,
		Chunk:        chunkOf(action, len(keys)),
		Queue:        action.Queue,
		Timeout:      int64(action.Timeout),
		// The program that asked may not read the records.
		WithoutTitles: asked.withoutTitles,
		NamesViewed:   pg.namesViewed,
	}
	if kind == queuedRecord {
		run.Version = asked.version
	}
	if kind != queuedPage {
		run.Origin, run.WithoutTitles = pg.resource.originAt(r, pg.panel), run.WithoutTitles || pg.resource.keptOut(r) != nil
		if parent, _, key, slug := pg.resource.parentRecord(); parent != nil {
			run.Parent, run.ParentKey, run.Nested = parent.Labels().Slug, key, slug
		}
	}
	// A request that is canceled halfway would leave the run's lock held, or a batch without its last jobs.
	ctx := context.WithoutCancel(r)
	if action.WithoutOverlapping {
		if run.Lock, err = pg.panel.claimRun(ctx, &run); err != nil {
			return "", "", err
		}
	}
	user := pg.panel.users.Current(r)
	chunks := make([]any, run.chunks())
	for chunk := range chunks {
		chunks[chunk] = pg.panel.jobs.runChunk(run.part(chunk), chunk, user)
	}
	pending := queue.NewBatch(chunks...).
		Name(run.Origin.batchName("action", run.Action)).
		AllowFailures().
		Finally(pg.panel.jobs.runFinished(run, user))
	if run.Queue != "" {
		pending = pending.OnQueue(run.Queue)
	}
	batch, err := pending.Dispatch(ctx)
	if err != nil {
		return "", "", errors.Join(err, run.release(ctx))
	}
	if err := pg.panel.followRun(ctx, followedRun{Batch: string(batch), Label: run.Label, Records: int64(len(keys))}); err != nil {
		return "", "", err
	}
	started := startedRun{Run: run.ID, Owner: run.Origin.Owner, Workplace: run.Origin.workplace(), Action: run.Action}
	if err := cache.Put(ctx, startedRunKey(string(batch)), started, queuedRunLifetime); err != nil {
		return "", "", err
	}

	return run.Label, string(batch), nil
}

// claimRun takes the lock of the run's action in its panel and tenant, which expires with the run should its batch
// never end, and refuses the run with a 409 while another run holds it.
func (p *panel) claimRun(ctx context.Context, run *queuedRun) (*heldLock, error) {
	name := names.CacheKey("halogen.queued-run.lock", run.Origin.workplace(), run.Origin.batchName("action", run.Action))
	lock := cache.Lock(name, queuedRunLifetime)
	held, err := lock.Acquire(ctx)
	switch {
	case err != nil:
		return nil, err
	case !held:
		return nil, web.Errorf(http.StatusConflict, "%s", p.trans(ctx, "actions.queued.overlapping", map[string]string{"label": run.Label}))
	}

	return &heldLock{Name: name, Owner: lock.Owner()}, nil
}

// release lets the next run of an action without overlapping start.
func (run *queuedRun) release(ctx context.Context) error {
	if run.Lock == nil {
		return nil
	}
	_, err := cache.RestoreLock(run.Lock.Name, run.Lock.Owner).Release(ctx)

	return err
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

// findRun answers the run of the batch id that the request's user started in the request's panel and tenant, and
// false for any other.
func (p *panel) findRun(r *web.Request, id string) (schema.RunStatus, bool, error) {
	started, ok, err := cache.Get[startedRun](r, startedRunKey(id))
	if err != nil || !ok {
		return schema.RunStatus{}, false, err
	}
	if started.Owner != auth.ID(r) || started.Workplace != originOf(r, p, "").workplace() {
		return schema.RunStatus{}, false, nil
	}
	records, ended, err := cache.Get[[]schema.RecordOutcome](r, endedRunKey(started.Run))
	if err != nil {
		return schema.RunStatus{}, false, err
	}
	batch, found, err := queue.FindBatch(r, queue.BatchID(id))
	if err != nil {
		return schema.RunStatus{}, false, err
	}
	cancelled := found && batch.CancelledAt != nil
	state := schema.RunStatus{ID: id, Action: started.Action, Status: schema.RunStateFinished, Progress: 100}
	switch {
	case ended || !found:
		if cancelled {
			state.Status = schema.RunStateCancelled
		}
		state.Records = records
	case cancelled:
		state.Status, state.Progress = schema.RunStateCancelled, batch.Progress()
	default:
		state.Status, state.Progress = schema.RunStateQueued, batch.Progress()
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
	storing := req.WithContext(context.WithoutCancel(req))
	// A killed worker leaves what its records came to so far.
	var kept queuedOutcomes
	keep := func(ended []schema.RecordOutcome, running string) {
		kept = queuedOutcomes{Records: slices.Clone(ended), Running: running}
		if err := cache.Put(storing, run.outcomeKey(chunk), kept, queuedRunLifetime); err != nil {
			req.Report(err)
		}
	}
	outcomes, err := pg.runQueued(req.WithContext(gathered), run, keep)
	switch {
	case isTimedOut(ctx):
		if err != nil || !outcomes.settled {
			outcomes = run.outOfTime(req, pg.panel, kept, outcomes.together)
		}
		req, err = storing, context.Cause(ctx)
	case err != nil:
		return jobError(err)
	}
	if err := cache.Put(req, run.outcomeKey(chunk), outcomes, queuedRunLifetime); err != nil {
		return err
	}
	pg.panel.progressed(req, user, string(queue.AttemptOf(ctx).Batch()))

	return err
}

// The job's run holds its chunk's keys alone. Those that ended keep their outcome, and the record that was running
// failed, or all of them in the transaction of a run that writes them together. A toast says that a run on no record or
// on one didn't finish.
func (run *queuedRun) outOfTime(ctx context.Context, p *panel, kept queuedOutcomes, together bool) queuedOutcomes {
	outcomes := queuedOutcomes{Records: slices.Clip(kept.Records)}
	for _, key := range run.Keys[min(len(kept.Records), len(run.Keys)):] {
		outcome := p.outOfTime(ctx, key)
		if run.Kind == queuedBulk && !together && key != kept.Running {
			outcome.Outcome = schema.OutcomeNotAttempted
		}
		outcomes.Records = append(outcomes.Records, outcome)
	}
	if outcomes.Records == nil {
		outcomes.Records = []schema.RecordOutcome{}
	}
	if run.Kind != queuedBulk {
		outcomes.Toast = &NewNotification(p.trans(ctx, "actions.queued.not_finished", map[string]string{"label": run.Label})).
			Body(p.trans(ctx, "actions.queued.out_of_time", nil)).
			Status(schema.StatusDanger).toast
	}

	return outcomes
}

func (p *panel) outOfTime(ctx context.Context, key string) schema.RecordOutcome {
	reason := p.trans(ctx, "actions.queued.out_of_time", nil)

	return schema.RecordOutcome{Key: key, Outcome: schema.OutcomeFailed, Reason: &reason}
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
	req = req.WithContext(log.WithHidden(p.accounts.Confirmed(admitted, user), queuedMarker, true))
	if run.Kind == queuedPage {
		return &resourcePages{panel: p}, req, nil
	}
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
		offered := offersRecordAction(run.Action)
		if run.Kind == queuedBulk {
			offered = offersBulkAction(run.Action)
		}
		mp, err := pages.bindOffering(req, run.Origin.Relation, offered)
		if err != nil {
			return nil, nil, err
		}
		pages = mp.resourcePages
	}
	pages.namesViewed = run.NamesViewed

	return pages, req, nil
}

// The input is validated again, but the request already counted the run against the throttle.
func (pg *resourcePages) runQueued(r *web.Request, queued *queuedRun, keep func(ended []schema.RecordOutcome, running string)) (queuedOutcomes, error) {
	values, err := validate.Members(queued.Input)
	if err != nil {
		return queuedOutcomes{}, err
	}
	run := actionRun{values: values, version: queued.Version, versions: queued.Versions, batch: queued.ID, queued: true, keep: keep}
	var ok bool
	switch queued.Kind {
	case queuedRecord:
		if run.action, ok = pg.recordAction(queued.Action); !ok {
			return queuedOutcomes{}, web.Errorf(http.StatusNotFound, "Not Found")
		}
		return pg.runQueuedRecord(r, run, queued.Keys[0])
	case queuedRecordLess:
		if run.action, ok = pg.recordLessAction(queued.Action); !ok {
			return queuedOutcomes{}, web.Errorf(http.StatusNotFound, "Not Found")
		}
		return pg.runQueuedAlone(r, run, onResource(pg.resource.Labels().Slug, queued.Action))
	case queuedPage:
		action, allows, place, ok := pg.panel.headerAction(queued.Origin.Resource, queued.Action)
		if !ok {
			return queuedOutcomes{}, web.Errorf(http.StatusNotFound, "Not Found")
		}
		if err := allows(r); err != nil {
			return queuedOutcomes{}, err
		}
		run.action = action
		return pg.runQueuedAlone(r, run, place)
	}
	if run.action, ok = findAction(pg.placed(placeToolbar), queued.Action); !ok || run.action.Kind != bind.ActionBulk {
		return queuedOutcomes{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if run, err = pg.prepare(r, run); err != nil {
		return queuedOutcomes{}, err
	}
	// An atomic run and a collection's write every record or none.
	together := run.action.Atomic || run.action.HandleCollection != nil
	ran, err := pg.run(r, run.onKeys(queued.Keys))
	if err != nil {
		return queuedOutcomes{together: together}, err
	}

	settled := !together || slices.ContainsFunc(ran.outcomes, func(outcome schema.RecordOutcome) bool {
		return outcome.Outcome == schema.OutcomeSucceeded
	})

	return queuedOutcomes{Records: ran.outcomes, Toast: pg.queuedToast(r, ran.result), settled: settled, together: together}, nil
}

func (pg *resourcePages) runQueuedRecord(r *web.Request, run actionRun, key string) (queuedOutcomes, error) {
	result, err := func() (*bind.Result, error) {
		record, err := pg.resource.find(r, key)
		if err != nil {
			return nil, err
		}
		if err := pg.offers(r, run.action, record); err != nil {
			return nil, err
		}
		if run, err = pg.prepare(r, run); err != nil {
			return nil, err
		}
		ran, err := pg.run(r, run.onRecord(key, record))
		return ran.result, err
	}()
	outcome := schema.RecordOutcome{Key: key, Outcome: schema.OutcomeSucceeded}
	toast, reason, err := pg.ranOnce(r, result, err)
	if err != nil {
		return queuedOutcomes{}, err
	}
	if reason != nil {
		outcome.Outcome, outcome.Reason = schema.OutcomeFailed, reason
	}

	return queuedOutcomes{Records: []schema.RecordOutcome{outcome}, Toast: toast, settled: reason == nil}, nil
}

// runQueuedAlone runs an action on no record of a resource's or a page's header, as the request would have.
func (pg *resourcePages) runQueuedAlone(r *web.Request, run actionRun, place runPlace) (queuedOutcomes, error) {
	result, err := func() (*bind.Result, error) {
		err := pg.offers(r, run.action, nil)
		if err == nil {
			run, err = pg.prepare(r, run)
		}
		if err != nil {
			return nil, err
		}
		ran, err := pg.run(r, run.at(place))
		return ran.result, err
	}()
	toast, reason, err := pg.ranOnce(r, result, err)

	return queuedOutcomes{Records: []schema.RecordOutcome{}, Toast: toast, settled: reason == nil}, err
}

// A refusal is the run's outcome, as its toast during the request would say, with its reason.
func (pg *resourcePages) ranOnce(r *web.Request, result *bind.Result, err error) (*schema.Notification, *string, error) {
	switch status := web.StatusOf(err); {
	case err == nil:
		return pg.queuedToast(r, result), nil, nil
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
		return &NewNotification(reason).Status(schema.StatusDanger).toast, &reason, nil
	}

	return nil, nil, err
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
	if err := run.release(req); err != nil {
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
	outOfTime := p.trans(ctx, "actions.queued.out_of_time", nil)
	records := []schema.RecordOutcome{}
	var toast *schema.Notification
	missing := false
	for chunk := range run.chunks() {
		outcomes, ok, err := cache.Get[queuedOutcomes](ctx, run.outcomeKey(chunk))
		if err != nil {
			return nil, nil, err
		}
		missing = missing || !ok
		reason := &notRun
		if ok && !cancelled {
			reason = &outOfTime
		}
		records = append(records, outcomes.Records...)
		// The records come in the order of their keys.
		for _, key := range run.chunkKeys(chunk)[min(len(outcomes.Records), len(run.chunkKeys(chunk))):] {
			if key == outcomes.Running {
				records = append(records, p.outOfTime(ctx, key))
			} else {
				records = append(records, schema.RecordOutcome{Key: key, Outcome: schema.OutcomeNotAttempted, Reason: reason})
			}
		}
		if toast == nil {
			toast = outcomes.Toast
		}
	}
	switch {
	case toast != nil:
		return &Notification{toast: *toast}, records, nil
	case run.Kind == queuedBulk:
		return p.bulkSummary(ctx, run.Label, false, records, run.SuccessTitle, run.FailureTitle), records, nil
	case missing:
		return NewNotification(p.trans(ctx, "actions.queued.not_finished", map[string]string{"label": run.Label})).
			Body(notRun).
			Status(schema.StatusDanger), records, nil
	}

	// An action that ran without a toast of its own.
	return NewNotification(p.trans(ctx, "actions.queued.finished", map[string]string{"label": run.Label})).
		Status(schema.StatusSuccess), records, nil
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
	if err := broadcast.Send(ctx, userChannel(ctx, p.users.Type(), key), queuedRunEvent, map[string]string{"id": id}); err != nil {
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

func (p *panel) queuedRunsKey(ctx context.Context, user string) string {
	if name := registry.From(ctx).UserType(p.users.Type()); name != "" {
		return names.CacheKey("halogen.queued-runs", name, user)
	}

	return names.CacheKey("halogen.queued-runs", user)
}

// An import that its user tries again before a page showed that it stopped is followed already.
func (p *panel) followRun(ctx context.Context, run followedRun) error {
	return changeRuns(ctx, p.queuedRunsKey(ctx, auth.ID(ctx)), func(_ context.Context, runs []followedRun) ([]followedRun, error) {
		return append(slices.DeleteFunc(runs, func(followed followedRun) bool { return followed.id() == run.id() }), run), nil
	})
}

// The lock keeps the runs that two tabs start at once.
func changeRuns(ctx context.Context, key string, change func(context.Context, []followedRun) ([]followedRun, error)) error {
	return turn.Run(ctx, key+":lock", queuedRunsLock, queuedRunsLock, func(ctx context.Context) error {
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
	key := p.queuedRunsKey(ctx, user)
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
func (p *panel) shareQueuedRuns(ctx context.Context, props inertia.Props, user, base string) {
	runs := inertia.Lazy(func(ctx context.Context) ([]schema.QueuedRun, error) {
		return p.queuedRuns(ctx, user, base)
	})
	if p.broadcasting.isConnected() {
		runs.LiveOn(userChannel(ctx, p.users.Type(), user), queuedRunBroadcast{})
	}
	props["queuedRuns"] = runs
}

// The router takes /queued-runs/{run} and /{tenant}/database-notifications as equally specific.
func (p *panel) queuedRunRoutes(route *routing.Router) {
	route.Delete("/queued-runs/{run}", p.cancelQueuedRun).Name("queued-runs.destroy")
}

func (p *panel) cancelQueuedRun(r *web.Request) *web.Response {
	id := r.PathValue("run")
	followed, _, err := cache.Get[[]followedRun](r, p.queuedRunsKey(r, auth.ID(r)))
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

// queuedPageProblems names the queued actions of the pages' headers, which tell their users how they went in a
// database notification, in a panel that keeps none.
func (p *panel) queuedPageProblems() []error {
	if p.notifications.store != nil {
		return nil
	}
	var problems []error
	check := func(page string, bound []bind.ActionItem) {
		for _, action := range bind.Actions(bound) {
			if isQueued(action) {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s's %s action runs on the queue and tells its user how it went in a database notification: add DatabaseNotifications to the panel", p.id, page, action.Schema.Name))
			}
		}
	}
	for _, page := range p.pages {
		check(page.path()+" page", page.boundHeader)
	}
	for _, page := range p.customPages {
		check(page.slug+" page", page.bound)
	}
	for _, dashboard := range p.dashboards {
		name := "home dashboard"
		if !dashboard.isHome() {
			name = dashboard.slug + " dashboard"
		}
		check(name, dashboard.boundActions)
	}

	return problems
}

func (r *resource) queuedActions() []string {
	var names []string
	for place := range places {
		for _, action := range bind.Actions(r.resolved.actions.bound[place]) {
			if isQueued(action) && !slices.Contains(names, action.Schema.Name) {
				names = append(names, action.Schema.Name)
			}
		}
	}

	return names
}
