package halogen

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"path"
	"reflect"
	"strconv"
	"strings"
	"time"

	"github.com/oklog/ulid/v2"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/log"
	"go.laravel.com/queue"
	"go.laravel.com/urls"
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/importrun"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/schema"
)

// Each row is recorded in the transaction that writes it, so that a chunk that runs again skips it.
const importedRowsTable = "imported_rows"

// The run waits once for each batch rather than once for each chunk.
const importBatchChunks = 10

// A batch's callback runs once and its error is only logged, so the run also reads the batch at this interval.
const importBatchCheck = 10 * time.Minute

// The hidden context value holds the import, so that the listeners of its run's end have it.
const importMarker = "halogen.import"

// How long a start or a retry holds its list, and waits for another one's.
const importTurn = 5 * time.Second

// The newest runs into a list among which one that goes on is looked for: one that was tried again may be older than
// the runs since.
const importListRuns = 1000

func importProgressKey(id string) string {
	return "halogen.import-progress." + id
}

func (i *queuedImport) batches() [][2]int {
	var batches [][2]int
	for first := 0; first < i.Chunks; first += importBatchChunks {
		batches = append(batches, [2]int{first, min(first+importBatchChunks, i.Chunks)})
	}

	return batches
}

func (i *queuedImport) batchToken(n int) workflow.Token[bool] {
	return workflow.Token[bool]("halogen.import." + i.ID + ".batch." + strconv.Itoa(n))
}

// The run claims the tokens at its start, so that a batch that finishes before the run waits for it isn't lost.
func (i *queuedImport) tokens() []string {
	tokens := make([]string, len(i.batches()))
	for n := range tokens {
		tokens[n] = string(i.batchToken(n))
	}

	return tokens
}

// One import of a user's into a list runs at a time, under one panel and tenant.
func (i *queuedImport) uniqueKey() string {
	at := i.Origin

	return names.Stored("halogen.import." + pathSegment(at.Owner) + "/" + at.Panel + "/" + pathSegment(at.TenantKey) + "/" + at.list())
}

// The store gives a run's unique key up once it fails, and a retry doesn't take it again. So a start and a retry take
// turns, and each is given the user's run into the list that goes on, if there is one.
func (i *queuedImport) inTurn(ctx context.Context, start func(ctx context.Context, going workflow.RunID) error) error {
	list := i.uniqueKey()

	return turn.Run(ctx, names.CacheKey("halogen.imports.turn", list), importTurn, importTurn, func(ctx context.Context) error {
		runs, err := workflow.Runs(ctx, workflow.Filter{Attributes: map[string]string{importrun.List: list}, Limit: importListRuns})
		if err != nil {
			return err
		}
		for _, run := range runs {
			if !run.Status.Ended() {
				return start(ctx, run.ID)
			}
		}
		return start(ctx, "")
	})
}

func (i *queuedImport) storage() files.Storage {
	return files.Storage{Disk: i.Disk}
}

func (i *queuedImport) chunkFile(chunk int) string {
	return fmt.Sprintf("%s/%06d.json", i.work(), chunk)
}

func (i *queuedImport) resultFile(chunk int) string {
	return fmt.Sprintf("%s/%06d.result", i.work(), chunk)
}

func (i *queuedImport) chunkRows(chunk int) int {
	return min(i.ChunkSize, i.Rows-chunk*i.ChunkSize)
}

func (i *queuedImport) forget(ctx context.Context) error {
	if err := i.storage().Use(ctx).DeleteDirectory(ctx, i.work()); err != nil {
		return err
	}
	if _, err := db.Table(importedRowsTable).Where("import_id", "=", i.ID).Delete(ctx); err != nil {
		return err
	}

	return cache.Forget(ctx, importProgressKey(i.ID))
}

func importOfWorkFile(file string) (string, bool) {
	directory := path.Dir(file)
	id := path.Base(directory)
	if path.Base(path.Dir(directory)) != "imports" {
		return "", false
	}
	if _, err := ulid.ParseStrict(id); err != nil {
		return "", false
	}

	return id, true
}

// A run that failed keeps its rows' record for workflow:retry until the panel's ExportsRetention passes.
func (p *panel) pruneImportedRows(ctx context.Context, imports []string) error {
	cutoff := date.Now(ctx).Add(-p.retention())
	var stale []any
	for _, id := range imports {
		if started, err := ulid.ParseStrict(id); err == nil && started.Timestamp().Before(cutoff) {
			stale = append(stale, id)
		}
	}
	if len(stale) == 0 {
		return nil
	}
	exists, err := db.From(ctx).Schema().HasTable(ctx, importedRowsTable)
	if err != nil || !exists {
		return err
	}
	_, err = db.Table(importedRowsTable).WhereIn("import_id", stale).Delete(ctx)

	return err
}

func startImport(req *web.Request, p *panel, run queuedImport, label string) error {
	// A retry reads the list of a run that no worker has taken yet.
	start := workflow.Attribute("resource", names.Stored(run.Origin.Resource)).
		Attribute(importrun.Import, run.ID).
		Attribute(importrun.Rows, strconv.Itoa(run.Rows)).
		Attribute(importrun.List, run.uniqueKey())
	if run.Origin.Relation != "" {
		start = start.Attribute("relation", names.Stored(run.Origin.Relation))
	}
	for _, token := range run.tokens() {
		start = start.ClaimToken(token)
	}
	marked := log.WithHidden(req, importMarker, run)
	started := workflow.Started{Outcome: workflow.StartedExisting}
	err := run.inTurn(marked, func(ctx context.Context, going workflow.RunID) (err error) {
		if going != "" {
			return nil
		}
		_, err = p.followImport(ctx, run, label, int64(run.Rows), func(ctx context.Context) (_ bool, err error) {
			started, err = start.StartOnce(ctx, run.uniqueKey(), p.jobs.importWorkflow(run))
			return started.Outcome != workflow.StartedExisting, err
		})
		return err
	})
	if err != nil {
		return err
	}
	if started.Outcome == workflow.StartedExisting {
		if err := run.forget(req); err != nil {
			return err
		}
		return refuseFile(p.trans(req, "imports.file.running", nil))
	}

	return nil
}

// followImport has the pages follow the import that start starts, unless it starts none.
func (p *panel) followImport(ctx context.Context, im queuedImport, label string, rows int64, start func(context.Context) (bool, error)) (bool, error) {
	followed := followedRun{ID: im.ID, Kind: followedImport, Label: p.trans(ctx, "imports.progress", map[string]string{"label": label}), Records: rows}
	if err := p.followRun(ctx, im.Origin, followed); err != nil {
		return false, err
	}
	started, err := start(ctx)
	if err != nil || !started {
		return false, errors.Join(err, p.unfollowRun(ctx, im.Origin, im.ID))
	}

	return true, nil
}

func (p *panel) importRetryURL(ctx context.Context, at origin, id string) (string, error) {
	return urls.Route(ctx, p.transferRoute(at, importsRoute+".retry"), at.routeParams("import", id)...)
}

// The workflow's name is on the runs that wait, so it stays as it is.
func importWorkflowName(user reflect.Type) string {
	return "halogen.import:" + user.String()
}

func (im *queuedImport) run(run *workflow.Run, jobs panelJobs) error {
	run.SetAttribute(importrun.Import, im.ID)
	run.SetAttribute(importrun.Rows, strconv.Itoa(im.Rows))
	run.SetAttribute(importrun.List, im.uniqueKey())
	batches, err := run.Step("plan", func(context.Context) ([][2]int, error) { return im.batches(), nil })
	if err != nil {
		return err
	}
	for n, chunks := range batches {
		batch, err := run.Step(fmt.Sprintf("dispatch batch %d", n), func(ctx context.Context) (queue.BatchID, error) {
			batch, err := im.dispatchBatch(ctx, jobs, run.ID(), n, chunks)
			return batch, stepError(err)
		})
		if err != nil {
			return err
		}
		if err := awaitImportBatch(run, im, n, batch); err != nil {
			return err
		}
		err = run.Do(fmt.Sprintf("complete batch %d", n), func(ctx context.Context) error {
			return stepError(im.completeBatch(ctx, jobs, run.ID(), chunks))
		})
		if err != nil {
			return err
		}
	}
	if err := run.Do("finish", func(ctx context.Context) error { return stepError(im.finish(ctx, jobs)) }); err != nil {
		return err
	}

	return run.Do("forget", im.forget)
}

func (im *queuedImport) fail(ctx context.Context, jobs panelJobs) error {
	im.tellEnd(ctx, ImportEndFailed)
	user, err := jobs.user(ctx, im.Origin.Owner)
	if err != nil {
		return err
	}
	p, req, err := restoreRequest(ctx, im.Origin, user)
	if err != nil {
		return err
	}
	notification := NewNotification(p.trans(req, "imports.failed.title", nil)).
		Body(p.trans(req, "imports.failed.body", nil)).
		Status(schema.StatusDanger)
	kept, err := im.storage().Use(req).Exists(req, im.chunkFile(0))
	if err != nil {
		return err
	}
	if kept {
		retry, err := p.importRetryURL(req, im.Origin, im.ID)
		if err != nil {
			return err
		}
		notification.Actions(NewNotificationAction(p.trans(req, "imports.failed.retry", nil)).RunURL(retry).MarkAsRead().Close())
	}

	return p.tellRun(req, im.Origin, im.ID, notification)
}

func (p *panel) importListeners() []laravel.Listener {
	return []laravel.Listener{
		laravel.Listen(func(ctx context.Context, e workflow.RunCancelled) error {
			im, ok := p.importOf(ctx, e.Workflow)
			if !ok {
				return nil
			}
			// A batch in flight tells of the end and deletes the files itself, once its jobs have stopped.
			inFlight, err := im.hasBatchInFlight(ctx, e.RunID)
			if err != nil || inFlight {
				return err
			}
			return im.cancelled(ctx)
		}),
	}
}

func (p *panel) importOf(ctx context.Context, name string) (*queuedImport, bool) {
	im, ok := log.Hidden[queuedImport](ctx, importMarker)

	return &im, ok && im.Origin.Panel == p.id && name == importWorkflowName(p.users.Type())
}

// A chunk that has run left its result.
func (im *queuedImport) hasBatchInFlight(ctx context.Context, id workflow.RunID) (bool, error) {
	run, found, err := workflow.Find(ctx, id)
	if err != nil || !found {
		return false, err
	}
	queued := 0
	for _, step := range run.Steps {
		if strings.HasPrefix(step.Name, "dispatch batch ") {
			queued++
		}
	}
	disk := im.storage().Use(ctx)
	for chunk := range min(im.Chunks, queued*importBatchChunks) {
		if done, err := disk.Exists(ctx, im.resultFile(chunk)); err != nil || !done {
			return err == nil, err
		}
	}

	return false, nil
}

// A run cancelled as its batch finished comes here from the batch's callback and from the cancel.
func (im *queuedImport) cancelled(ctx context.Context) error {
	first, err := cache.Add(ctx, "halogen.import-cancelled."+im.ID, true, queuedRunLifetime)
	if err != nil {
		return err
	}
	if first {
		im.tellEnd(ctx, ImportEndCancelled)
		if err := im.endCancelled(ctx); err != nil {
			laravel.Report(ctx, err)
		}
	}

	return im.forget(ctx)
}

// The run alone says so, and the user's notifications don't, since the user cancelled it.
func (im *queuedImport) endCancelled(ctx context.Context) error {
	p, err := registeredPanel(ctx, im.Origin.Panel)
	if err != nil {
		return err
	}
	user, err := p.jobs.user(ctx, im.Origin.Owner)
	if err != nil {
		return err
	}
	_, req, err := restoreRequest(ctx, im.Origin, user)
	if err != nil {
		return err
	}
	notification := NewNotification(p.trans(req, "imports.cancelled.title", nil)).
		Body(p.trans(req, "imports.cancelled.body", nil)).
		Status(schema.StatusWarning)
	p.endRun(req, im.Origin, im.ID, notification.toast)
	p.announceRun(req, im.Origin.Owner, im.ID)

	return nil
}

// Its error is reported, so that the import's end goes on.
func (im *queuedImport) tellEnd(ctx context.Context, end ImportEnd) {
	p, err := registeredPanel(ctx, im.Origin.Panel)
	if err != nil {
		laravel.Report(ctx, err)
		return
	}
	written, refused, err := im.counts(ctx)
	if err != nil {
		laravel.Report(ctx, err)
		return
	}
	ctx = context.WithValue(context.WithValue(ctx, panelKey{}, p), loggedResourceKey{}, loggedResource{im.Slug, cmp.Or(im.LogName, im.Slug)})
	dispatch(ctx, ImportEnded{Panel: p.path, Resource: im.Slug, Actor: im.Origin.Owner, End: end, Written: written, Refused: refused})
}

// A chunk that a cancelled or failed run left has no result.
func (im *queuedImport) counts(ctx context.Context) (written, refused int, err error) {
	rows, err := db.Table(importedRowsTable).Where("import_id", "=", im.ID).Count(ctx)
	if err != nil {
		return 0, 0, err
	}
	disk := im.storage().Use(ctx)
	for chunk := range im.Chunks {
		done, err := disk.Exists(ctx, im.resultFile(chunk))
		if err != nil {
			return 0, 0, err
		}
		if !done {
			continue
		}
		failures, err := im.failuresOf(ctx, chunk)
		if err != nil {
			return 0, 0, err
		}
		refused += len(failures)
	}

	return int(rows), refused, nil
}

func (im *queuedImport) failuresOf(ctx context.Context, chunk int) ([]importFailure, error) {
	stored, err := im.storage().Use(ctx).Get(ctx, im.resultFile(chunk))
	if err != nil {
		return nil, err
	}
	var failures []importFailure
	err = json.Unmarshal(stored, &failures)

	return failures, err
}

func (im *queuedImport) dispatchBatch(ctx context.Context, jobs panelJobs, id workflow.RunID, n int, chunks [2]int) (queue.BatchID, error) {
	user, err := jobs.user(ctx, im.Origin.Owner)
	if err != nil {
		return "", err
	}
	parts := make([]any, 0, chunks[1]-chunks[0])
	for chunk := chunks[0]; chunk < chunks[1]; chunk++ {
		parts = append(parts, jobs.importChunk(*im, chunk, id, user))
	}

	return queue.NewBatch(parts...).
		Name(im.Origin.batchName("import")).
		AllowFailures().
		Finally(importBatchFinished{Import: *im, Run: id, Batch: n}).
		Dispatch(ctx)
}

// The token's inbox keeps a resume that arrives while the run reads the batch.
func awaitImportBatch(run *workflow.Run, im *queuedImport, n int, batch queue.BatchID) error {
	resumes := run.Inbox(im.batchToken(n))
	for check := 1; ; check++ {
		_, resumed, err := resumes.NextWithin(importBatchCheck)
		if err != nil || resumed {
			return err
		}
		ran, err := run.Step(fmt.Sprintf("check batch %d #%d", n, check), func(ctx context.Context) (bool, error) {
			found, ok, err := queue.FindBatch(ctx, batch)
			return err == nil && (!ok || found.Finished()), err
		})
		if err != nil || ran {
			return err
		}
	}
}

// A worker that stopped leaves a chunk unfinished, and the chunk skips the rows that it wrote.
func (im *queuedImport) completeBatch(ctx context.Context, jobs panelJobs, id workflow.RunID, chunks [2]int) error {
	disk := im.storage().Use(ctx)
	var user auth.Authenticatable
	for chunk := chunks[0]; chunk < chunks[1]; chunk++ {
		done, err := disk.Exists(ctx, im.resultFile(chunk))
		switch {
		case err != nil:
			return err
		case done:
			continue
		case user == nil:
			if user, err = jobs.user(ctx, im.Origin.Owner); err != nil {
				return err
			}
		}
		if err := im.runChunk(ctx, id, chunk, user); err != nil {
			return err
		}
	}

	return nil
}

func (im *queuedImport) runChunk(ctx context.Context, id workflow.RunID, chunk int, user auth.Authenticatable) error {
	info, found, err := workflow.Find(ctx, id)
	if err != nil {
		return err
	}
	if found && info.Status == workflow.Cancelled {
		return nil
	}
	p, resource, ctx, err := resume(ctx, im.Origin, user, bind.BuiltinImport)
	if err != nil {
		return err
	}
	p.beginRun(ctx, im.Origin, im.ID)
	written, tell := gather(ctx)
	defer tell()
	if err := resource.importChunk(written, p, im, chunk); err != nil {
		return err
	}
	// After the chunk's result, which marks it done, so that a chunk that
	// runs again after a stop counts its rows once at most.
	if _, err := cache.IncrementOrAdd(ctx, importProgressKey(im.ID), int64(im.chunkRows(chunk)), queuedRunLifetime); err != nil {
		return err
	}
	p.announceRun(ctx, im.Origin.Owner, im.ID)

	return nil
}

func (im *queuedImport) finish(ctx context.Context, jobs panelJobs) error {
	user, err := jobs.user(ctx, im.Origin.Owner)
	if err != nil {
		return err
	}
	p, resource, ctx, err := resume(ctx, im.Origin, user, bind.BuiltinImport)
	if err != nil {
		return err
	}

	return resource.finishImport(ctx, p, im)
}

type importBatchFinished struct {
	Import queuedImport   `json:"import"`
	Run    workflow.RunID `json:"run"`
	Batch  int            `json:"batch"`
}

// Resource returns the slug of the resource that the batch imports into.
func (j importBatchFinished) Resource() string { return j.Import.Origin.Resource }

// JobName names the callback.
func (importBatchFinished) JobName() string { return "halogen.imports.batch-finished" }

// Finally resumes the run's token for the batch. A run that is gone or was
// cancelled leaves the import's files behind, which this deletes, and a
// failed run keeps them for its retry.
func (j importBatchFinished) Finally(ctx context.Context) error {
	resumed, err := workflow.Resume(ctx, j.Import.batchToken(j.Batch), true)
	if err != nil || resumed != workflow.ResumeNotFound {
		return err
	}
	info, found, err := workflow.Find(ctx, j.Run)
	switch {
	case err != nil:
		return err
	case !found:
		return j.Import.forget(ctx)
	case info.Status == workflow.Cancelled:
		return j.Import.cancelled(ctx)
	}

	return nil
}

// importRun is the run of an import, as its attributes find it.
type importRun struct {
	id     workflow.RunID
	status workflow.Status
	rows   int64
	list   string
	// finishedAt is zero while the run goes on.
	finishedAt time.Time
}

func findImportRun(ctx context.Context, id string) (importRun, bool, error) {
	runs, err := workflow.Runs(ctx, workflow.Filter{Attributes: map[string]string{importrun.Import: id}, Limit: 1})
	if err != nil || len(runs) == 0 {
		return importRun{}, false, err
	}
	rows, _ := strconv.ParseInt(runs[0].Attributes[importrun.Rows], 10, 64)

	return importRun{id: runs[0].ID, status: runs[0].Status, rows: rows, list: runs[0].Attributes[importrun.List], finishedAt: runs[0].FinishedAt}, true, nil
}
