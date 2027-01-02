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
	"go.laravel.com/config"
	"go.laravel.com/date"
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
	"halogenhq.dev/halogen/internal/icons"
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
	// How long a run shows after its end, on every page that asks.
	endedRunLifetime = time.Minute
	// How long a run whose jobs are done, or can't be found, waits for its notification.
	unansweredRunLifetime = 5 * time.Minute
	queuedRunEvent        = "halogen.queued-run"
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
	SuccessTitle string            `json:"successTitle,omitzero"`
	FailureTitle string            `json:"failureTitle,omitzero"`
	Kind         queuedKind        `json:"kind"`
	Keys         []string          `json:"keys"`
	Versions     map[string]string `json:"versions,omitzero"`
	Version      string            `json:"version,omitzero"`
	Input        jsontext.Value    `json:"input,omitzero"`
	Chunk        int               `json:"chunk"`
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
	// Tenant is how the run's events name the tenant.
	Tenant string `json:"tenant,omitzero"`
	// Records counts the keys of the whole run in a job that has those of its
	// chunk.
	Records int `json:"records,omitzero"`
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
	run.Records = len(run.Keys)
	run.Keys = run.chunkKeys(chunk)
	if len(run.Versions) > 0 {
		versions := make(map[string]string, len(run.Keys))
		for _, key := range run.Keys {
			if version, ok := run.Versions[key]; ok {
				versions[key] = version
			}
		}
		run.Versions = versions
	}

	return run
}

func (run *queuedRun) started(ctx context.Context, p *panel) QueuedActionStarted {
	started := QueuedActionStarted{
		Run: run.ID, Panel: p.path, Tenant: run.Tenant, Action: run.Action, Label: run.Label,
		Actor: run.Origin.Owner, Origin: OriginOf(ctx), Records: max(run.Records, len(run.Keys)),
	}
	if run.Kind == queuedPage {
		started.Page = run.Origin.Resource
	} else {
		started.Resource = run.Origin.list()
	}

	return started
}

func (run *queuedRun) ended(ctx context.Context, p *panel, records []schema.RecordOutcome, end QueuedActionEnd) QueuedActionEnded {
	at := run.started(ctx, p)
	succeeded := 0
	for _, record := range records {
		if record.Outcome == schema.OutcomeSucceeded {
			succeeded++
		}
	}

	return QueuedActionEnded{
		Run: at.Run, Panel: at.Panel, Tenant: at.Tenant, Resource: at.Resource, Page: at.Page, Action: at.Action, Label: at.Label,
		Actor: at.Actor, Origin: at.Origin, Records: at.Records, Succeeded: succeeded, End: end,
	}
}

func (run *queuedRun) outcomeKey(chunk int) string {
	return fmt.Sprintf("halogen.queued-run.%s.%d", run.ID, chunk)
}

type queuedOutcomes struct {
	Records []schema.RecordOutcome `json:"records"`
	Toast   *schema.Notification   `json:"toast,omitzero"`
	File    *keptFile              `json:"file,omitzero"`
	// Running is the key of the record that a job which hasn't ended, or was killed, runs on.
	Running string `json:"running,omitzero"`
	// result is what the job's run answered, whose file it keeps.
	result *bind.Result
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
	if isQueued(action) && slices.ContainsFunc(action.Inputs, upload.TakesFiles) {
		return "which runs on the queue, whose jobs have no session for the files that its modal uploads: drop its Queued or its file fields"
	}

	return ""
}

func (pg *resourcePages) queue(r *web.Request, run actionRun, kind queuedKind, keys []string) *web.Response {
	_, _, err := pg.enqueue(r, run, kind, keys, "")

	return pg.queued(r, err, web.Back())
}

// queueAlone queues the run of an action on no record of a resource's or a page's header.
func (pg *resourcePages) queueAlone(r *web.Request, run actionRun, place runPlace) *web.Response {
	_, _, err := pg.enqueue(r, run, place.queued, nil, place.page)
	back := web.Back()
	if page, ok := pg.ownPage(r, place); ok {
		back = web.Redirect(page)
	}

	return pg.queued(r, err, back)
}

// The page that back leads to follows the run. One that another run of its action holds back is refused there in a toast.
func (pg *resourcePages) queued(r *web.Request, err error, back *web.Response) *web.Response {
	switch {
	case err == nil:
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
	input, err := json.Marshal(keptValues(action.Inputs, asked.values))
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
	if tenant, ok := tenantOf(r); ok {
		run.Tenant = tenant.ID()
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
	followed := followedRun{
		ID:       run.ID,
		Kind:     followedAction,
		Queue:    run.Queue,
		Label:    run.Label,
		Records:  int64(len(keys)),
		HasParts: run.chunks() > 1,
	}
	if err := pg.panel.followRun(ctx, run.Origin, followed); err != nil {
		return "", "", errors.Join(err, run.release(ctx))
	}
	batch, err := pending.Dispatch(ctx)
	if err != nil {
		return "", "", errors.Join(err, pg.panel.unfollowRun(ctx, run.Origin, run.ID), run.release(ctx))
	}
	pg.panel.followBatch(ctx, run.Origin, run.ID, batch)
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
	isFirst, err := cache.Add(req, names.CacheKey("halogen.queued-run.running", run.ID), true, queuedRunLifetime)
	if err != nil {
		return err
	}
	if isFirst {
		pg.panel.beginRun(req, run.Origin, run.ID)
		dispatch(req, run.started(req, pg.panel))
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
	if err == nil {
		outcomes.File, err = run.keepFile(req, pg.panel, outcomes.result)
	}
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
	pg.panel.announceRun(req, run.Origin.Owner, run.ID)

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
	pages, err := p.pagesOf(req, run)
	if err != nil {
		return nil, nil, err
	}
	pages.namesViewed = run.NamesViewed

	return pages, req, nil
}

// pagesOf returns the pages of the resource that the run ran at, or of its relation manager, whose owner is the record
// of r.
func (p *panel) pagesOf(r *web.Request, run *queuedRun) (*resourcePages, error) {
	pages := &resourcePages{panel: p, resource: p.resourceBySlug(run.Origin.Resource)}
	if run.Parent != "" {
		parent := p.resourceBySlug(run.Parent)
		if parent == nil {
			return nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		nested := p.nestedChild(parent, run.Nested)
		if nested == nil {
			return nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		var err error
		if pages.resource, err = nested.nestUnder(r, p.base(r), run.ParentKey); err != nil {
			return nil, err
		}
	}
	if pages.resource == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if run.Origin.Relation != "" {
		offered := offersRecordAction(run.Action)
		if run.Kind == queuedBulk {
			offered = offersBulkAction(run.Action)
		}
		mp, err := pages.bindOffering(r, run.Origin.Relation, offered)
		if err != nil {
			return nil, err
		}
		pages = mp.resourcePages
	}

	return pages, nil
}

// The input is validated again, but the request already counted the run against the throttle.
func (pg *resourcePages) runQueued(r *web.Request, queued *queuedRun, keep func(ended []schema.RecordOutcome, running string)) (queuedOutcomes, error) {
	values, err := validate.Members(queued.Input)
	if err != nil {
		return queuedOutcomes{}, err
	}
	run := actionRun{values: values, version: queued.Version, versions: queued.Versions, batch: queued.ID, queued: true, confirmed: true, keep: keep}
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

	return queuedOutcomes{Records: ran.outcomes, Toast: pg.queuedToast(r, ran.result), result: ran.result, settled: settled, together: together}, nil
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

	return queuedOutcomes{Records: []schema.RecordOutcome{outcome}, Toast: toast, result: result, settled: reason == nil}, nil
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

	return queuedOutcomes{Records: []schema.RecordOutcome{}, Toast: toast, result: result, settled: reason == nil}, err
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

func (run *queuedRun) finish(ctx context.Context, cancelled bool, user auth.Authenticatable) error {
	if err := run.release(ctx); err != nil {
		return err
	}
	if isTold, err := isToldRun(ctx, run.ID); err != nil || isTold {
		return err
	}
	p, req, err := restoreRequest(ctx, run.Origin, user)
	if err != nil {
		return jobError(err)
	}
	notification, records, err := p.finishRun(req, run, cancelled)
	if err != nil {
		return err
	}
	if err := p.offerFile(req, run, notification); err != nil {
		return err
	}
	if run.WithoutTitles {
		untitle(records)
	}
	if err := cache.Put(req, endedRunKey(run.ID), records, queuedRunLifetime); err != nil {
		return err
	}
	if err := p.tellRun(req, run.Origin, run.ID, notification); err != nil {
		return err
	}
	end := QueuedActionEndFinished
	switch {
	case cancelled:
		end = QueuedActionEndCancelled
	case notification.toast.Status == schema.StatusDanger:
		end = QueuedActionEndFailed
	}
	dispatch(req, run.ended(req, p, records, end))
	for chunk := range run.chunks() {
		if err := cache.Forget(req, run.outcomeKey(chunk)); err != nil {
			laravel.Report(req, err)
		}
	}

	return nil
}

// offerFile has the notification of the run offer the file that it made, if any. The run on a selection that makes one
// is a single job's. A panel without UI has no page to open it on.
func (p *panel) offerFile(ctx context.Context, run *queuedRun, notification *Notification) error {
	outcomes, _, err := cache.Get[queuedOutcomes](ctx, run.outcomeKey(0))
	if err != nil || outcomes.File == nil || p.withoutUI {
		return err
	}
	offer, err := outcomes.File.action(ctx, p)
	if err != nil {
		return err
	}
	// The toast of the action's own result holds its actions in words.
	notification.toast.Actions = append(notification.toast.Actions, offer.action)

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

// tellRun tells the user on ctx how their run went, in their notifications and on the run that their pages follow. The run
// comes first, since a "Try again" in the notifications has it go on.
func (p *panel) tellRun(ctx context.Context, at origin, id string, notification *Notification) error {
	user := p.users.Current(ctx)
	if user == nil {
		return auth.DenyAsNotFound()
	}
	recipient := p.users.Value(user)
	told := notification.localized(recipientContext(ctx, recipient))
	p.endRun(ctx, at, id, told)
	if err := (&Notification{toast: told}).SendToDatabase(ctx, recipient); err != nil {
		return err
	}
	if err := cache.Put(ctx, toldRunKey(id), true, queuedRunLifetime); err != nil {
		laravel.Report(ctx, err)
	}
	p.announceRun(ctx, at.Owner, id)

	return nil
}

func toldRunKey(id string) string { return "halogen.queued-run.told:" + id }

// isToldRun reports whether the user knows how an export or a queued action went, so that a job which the queue hands
// out again does nothing.
func isToldRun(ctx context.Context, id string) (bool, error) { return cache.Has(ctx, toldRunKey(id)) }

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

type followedKind string

const (
	followedAction followedKind = "action"
	followedImport followedKind = "import"
	followedExport followedKind = "export"
)

type followedRun struct {
	ID   string       `json:"id"`
	Kind followedKind `json:"kind"`
	// Batch is empty until the run's batch is dispatched, and for an import, whose workflow has the import's ID.
	Batch string `json:"batch,omitzero"`
	// Queue is the queue that the run names, or empty for the connection's default.
	Queue    string    `json:"queue,omitzero"`
	Label    string    `json:"label"`
	Records  int64     `json:"records"`
	HasParts bool      `json:"hasParts,omitzero"`
	QueuedAt time.Time `json:"queuedAt"`
	// StartedAt is when its first job began, and zero while it waits for a worker.
	StartedAt time.Time `json:"startedAt,omitzero"`
	// Notification is how the run went, and Progress and IsCancelled what it came to by then.
	Notification *schema.Notification `json:"notification,omitzero"`
	EndedAt      time.Time            `json:"endedAt,omitzero"`
	Progress     *int                 `json:"progress,omitzero"`
	IsCancelled  bool                 `json:"isCancelled,omitzero"`
}

func (p *panel) queuedRunsKey(ctx context.Context, tenant, user string) string {
	return names.CacheKey("halogen.queued-runs", p.id, tenant, registry.From(ctx).UserType(p.users.Type()), user)
}

// followRun has the pages follow run from before its first job, which may end it at once. An import that its user tries
// again takes its earlier try's place.
func (p *panel) followRun(ctx context.Context, at origin, run followedRun) error {
	run.QueuedAt = date.Now(ctx)

	return changeRuns(ctx, p.queuedRunsKey(ctx, at.TenantKey, at.Owner), func(_ context.Context, runs []followedRun) ([]followedRun, error) {
		return append(slices.DeleteFunc(runs, func(followed followedRun) bool { return followed.ID == run.ID }), run), nil
	})
}

func (p *panel) unfollowRun(ctx context.Context, at origin, id string) error {
	return changeRuns(ctx, p.queuedRunsKey(ctx, at.TenantKey, at.Owner), func(_ context.Context, runs []followedRun) ([]followedRun, error) {
		return slices.DeleteFunc(runs, func(followed followedRun) bool { return followed.ID == id }), nil
	})
}

// followBatch gives the run its batch. The jobs go on whether the pages follow them or not, so an error is only reported.
func (p *panel) followBatch(ctx context.Context, at origin, id string, batch queue.BatchID) {
	p.changeRun(ctx, at, id, func(_ context.Context, run *followedRun) error {
		run.Batch = string(batch)
		return nil
	})
}

// beginRun tells the pages that the run's first job began. Each later job of it finds that it has.
func (p *panel) beginRun(ctx context.Context, at origin, id string) {
	runs, _, err := cache.Get[[]followedRun](ctx, p.queuedRunsKey(ctx, at.TenantKey, at.Owner))
	if err != nil {
		laravel.Report(ctx, err)
		return
	}
	if !slices.ContainsFunc(runs, func(run followedRun) bool { return run.ID == id && run.isWaiting() }) {
		return
	}
	p.changeRun(ctx, at, id, func(ctx context.Context, run *followedRun) error {
		run.StartedAt = date.Now(ctx)
		return nil
	})
	p.announceRun(ctx, at.Owner, id)
}

func (p *panel) hasBatch(ctx context.Context, at origin, id string) (bool, error) {
	runs, _, err := cache.Get[[]followedRun](ctx, p.queuedRunsKey(ctx, at.TenantKey, at.Owner))

	return slices.ContainsFunc(runs, func(run followedRun) bool { return run.ID == id && run.Batch != "" }), err
}

// The notifications tell of the end too, so an error is only reported.
func (p *panel) endRun(ctx context.Context, at origin, id string, notification schema.Notification) {
	p.changeRun(ctx, at, id, func(ctx context.Context, run *followedRun) error {
		state, err := run.state(ctx)
		if err != nil {
			return err
		}
		notification.IconNodes = icons.Of(notification)
		run.Notification, run.EndedAt = &notification, date.Now(ctx)
		run.Progress, run.IsCancelled = state.progress, state.isCancelled
		return nil
	})
}

func (p *panel) changeRun(ctx context.Context, at origin, id string, change func(context.Context, *followedRun) error) {
	err := changeRuns(ctx, p.queuedRunsKey(ctx, at.TenantKey, at.Owner), func(ctx context.Context, runs []followedRun) ([]followedRun, error) {
		if i := slices.IndexFunc(runs, func(run followedRun) bool { return run.ID == id }); i >= 0 {
			return runs, change(ctx, &runs[i])
		}
		return runs, nil
	})
	if err != nil {
		laravel.Report(ctx, err)
	}
}

// The lock keeps the runs that two tabs start at once, and those that two jobs end.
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
	progress    *int
	isCancelled bool
	// isOver is whether no job of the run is left, at overAt where a batch or a workflow tells.
	isOver bool
	overAt time.Time
}

func (f *followedRun) state(ctx context.Context) (runState, error) {
	switch {
	case f.Notification != nil:
		return runState{progress: f.Progress, isCancelled: f.IsCancelled, isOver: true, overAt: f.EndedAt}, nil
	case f.Kind == followedImport:
		return f.importState(ctx)
	}
	batch, found, err := queue.FindBatch(ctx, queue.BatchID(f.Batch))
	if err != nil {
		return runState{}, err
	}
	if !found {
		batch = &queue.Batch{TotalJobs: 1, PendingJobs: 1, FinishedAt: &f.QueuedAt}
	}
	// An export's batch is cancelled by the job that failed.
	state := runState{isCancelled: f.Kind == followedAction && batch.Cancelled(), isOver: batch.Finished()}
	if f.HasParts {
		state.progress = new(batch.Progress())
	}
	if batch.FinishedAt != nil {
		state.overAt = *batch.FinishedAt
	}

	return state, nil
}

func (f *followedRun) importState(ctx context.Context) (runState, error) {
	done, _, err := cache.Get[int64](ctx, importProgressKey(f.ID))
	if err != nil {
		return runState{}, err
	}
	state := runState{progress: new(int(min(done*100/max(f.Records, 1), 100))), isOver: true}
	run, found, err := findImportRun(ctx, f.ID)
	if err != nil || !found {
		return state, err
	}
	state.isCancelled, state.isOver, state.overAt = run.status == workflow.Cancelled, run.status.Ended(), run.finishedAt

	return state, nil
}

func (f *followedRun) canCancel(state runState) bool {
	return f.Notification == nil && !state.isCancelled && (f.Kind == followedImport || f.Kind == followedAction && f.Batch != "")
}

func (f *followedRun) isWaiting() bool {
	return f.Notification == nil && f.StartedAt.IsZero()
}

// workerCommand is the command of a worker that takes the run.
func (f *followedRun) workerCommand() string {
	if f.Queue == "" {
		return "laravel queue:work"
	}

	return "laravel queue:work --queue=" + f.Queue
}

func (f *followedRun) hasLeft(now time.Time, state runState) bool {
	if f.Notification != nil {
		return now.Sub(f.EndedAt) >= endedRunLifetime
	}
	wait := unansweredRunLifetime
	switch {
	case f.Kind == followedExport && f.Batch == "":
		// Its plan waits on the queue.
		wait = queuedRunLifetime
	case f.Kind == followedExport:
		// Its last job writes the whole file after the batch.
		wait += finishTries * (exportPlanTimeout + finishBackoff)
	}
	since := f.QueuedAt
	if state.overAt.After(since) {
		since = state.overAt
	}

	return state.isOver && now.Sub(since) >= wait
}

func (p *panel) queuedRuns(ctx context.Context, tenant, user, base string) ([]schema.QueuedRun, error) {
	key := p.queuedRunsKey(ctx, tenant, user)
	shown := []schema.QueuedRun{}
	runs, _, err := cache.Get[[]followedRun](ctx, key)
	if err != nil {
		return shown, err
	}
	hasLeft := false
	for _, run := range runs {
		state, err := run.state(ctx)
		if err != nil {
			return shown, err
		}
		if run.hasLeft(date.Now(ctx), state) {
			hasLeft = true
			continue
		}
		shows := schema.QueuedRun{
			ID:           run.ID,
			IsCancelled:  state.isCancelled,
			IsWaiting:    run.isWaiting(),
			Label:        run.Label,
			Notification: run.Notification,
			Progress:     state.progress,
			Records:      run.Records,
		}
		if run.canCancel(state) {
			shows.CancelURL = new(urls.To(ctx, base+"/queued-runs/"+url.PathEscape(run.ID)))
		}
		if run.isWaiting() {
			shows.Progress = nil
			if config.From(ctx).App.Debug {
				shows.WorkerCommand = run.workerCommand()
			}
		}
		shown = append(shown, shows)
	}
	if !hasLeft {
		return shown, nil
	}

	// Asked again under the lock, since the user may have tried an import again meanwhile.
	return shown, changeRuns(ctx, key, func(ctx context.Context, runs []followedRun) ([]followedRun, error) {
		var kept []followedRun
		for _, run := range runs {
			state, err := run.state(ctx)
			if err != nil {
				return nil, err
			}
			if !run.hasLeft(date.Now(ctx), state) {
				kept = append(kept, run)
			}
		}
		return kept, nil
	})
}

// A panel with tenants cancels a run under a tenant, so a page outside them shows none.
func (p *panel) shareQueuedRuns(r *web.Request, props inertia.Props, user auth.Authenticatable, base string) {
	runs := inertia.Lazy(func(ctx context.Context) ([]schema.QueuedRun, error) {
		page, err := p.pageOf(ctx, r, user)
		if err != nil {
			return nil, err
		}
		return p.queuedRuns(ctx, tenantKeyOf(page), user.AuthIdentifier(), base)
	})
	if p.broadcasting.isConnected() {
		runs.LiveOn(userChannel(r, p.users.Type(), user.AuthIdentifier()), queuedRunBroadcast{})
	}
	props["queuedRuns"] = runs
}

// The router takes /queued-runs/{run} and /{tenant}/database-notifications as equally specific.
func (p *panel) queuedRunRoutes(route *routing.Router) {
	route.Delete("/queued-runs/{run}", p.cancelQueuedRun).Name("queued-runs.destroy")
	route.Post("/queued-runs/files", p.openKeptFile).Name("queued-runs.files")
}

func (p *panel) cancelQueuedRun(r *web.Request) *web.Response {
	id := r.PathValue("run")
	followed, _, err := cache.Get[[]followedRun](r, p.queuedRunsKey(r, tenantKeyOf(r), auth.ID(r)))
	if err != nil {
		return web.Fail(err)
	}
	i := slices.IndexFunc(followed, func(run followedRun) bool { return run.ID == id && run.Kind != followedExport })
	if i < 0 {
		return web.Abort(http.StatusNotFound)
	}
	switch run := followed[i]; {
	case run.Notification != nil:
	case run.Kind == followedImport:
		var going importRun
		if going, _, err = findImportRun(r, run.ID); err == nil {
			_, err = workflow.Cancel(r, going.id, "its user cancelled it")
		}
	default:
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
