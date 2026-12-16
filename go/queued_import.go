package halogen

import (
	"context"
	"fmt"
	"path"
	"strconv"
	"time"

	"github.com/oklog/ulid/v2"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/log"
	"go.laravel.com/model"
	"go.laravel.com/queue"
	"go.laravel.com/urls"
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// Each row is recorded in the transaction that writes it, so that a chunk that runs again skips it.
const importedRowsTable = "imported_rows"

// The run waits once for each batch rather than once for each chunk.
const importBatchChunks = 10

// A batch's callback runs once and its error is only logged, so the run also reads the batch at this interval.
const importBatchCheck = 10 * time.Minute

// The hidden context value names the import, so that the pages of its user hear of its end.
const importMarker = "halogen.import"

// The run's attributes, by which "Try again" in the panel finds a failed run, checks that it is the user's, and
// follows it again, and by which an import finds another one of the user's into the list.
const (
	importAttribute      = "import"
	importRowsAttribute  = "rows"
	importFilesAttribute = "files"
	importListAttribute  = "list"
)

// How long a start or a retry holds its list, and waits for another one's.
const importTurn = 5 * time.Second

// The newest runs into a list among which one that goes on is looked for: one that was tried again may be older than
// the runs since.
const importListRuns = 1000

type importStart struct {
	Panel  string `json:"panel"`
	Owner  string `json:"owner"`
	Import string `json:"import"`
}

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

func (i *queuedImport) batchName() string {
	name := "halogen.import." + i.Origin.Resource
	if i.Origin.Relation != "" {
		name += "." + i.Origin.Relation
	}

	return name
}

// One import of a user's into a list runs at a time, under one panel and tenant.
func (i *queuedImport) uniqueKey() string {
	return "halogen.import." + files.Owner(i.Origin.Owner) + "." + i.Origin.path()
}

// The store gives a run's unique key up once it fails, and a retry doesn't take it again. So a start and a retry take
// turns, and each is given the user's run into the list that goes on, if there is one.
func (i *queuedImport) inTurn(ctx context.Context, start func(ctx context.Context, going workflow.RunID) error) error {
	list := i.uniqueKey()

	return cache.Lock(list+":lock", importTurn).BlockRun(ctx, importTurn, func(ctx context.Context) error {
		runs, err := workflow.Runs(ctx, workflow.Filter{Attributes: map[string]string{importListAttribute: list}, Limit: importListRuns})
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
func (p *Panel[U]) pruneImportedRows(ctx context.Context, imports []string) error {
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

func startImport[U auth.Authenticatable](req *web.Request, p *Panel[U], run queuedImport, label string) error {
	// A retry reads the list of a run that no worker has taken yet.
	start := workflow.Attribute("resource", run.Origin.Resource).Attribute(importListAttribute, run.uniqueKey())
	if run.Origin.Relation != "" {
		start = start.Attribute("relation", run.Origin.Relation)
	}
	for _, token := range run.tokens() {
		start = start.ClaimToken(token)
	}
	marked := log.WithHidden(req, importMarker, importStart{Panel: run.Origin.Panel, Owner: run.Origin.Owner, Import: run.ID})
	started := workflow.Started{Outcome: workflow.StartedExisting}
	err := run.inTurn(marked, func(ctx context.Context, going workflow.RunID) (err error) {
		if going == "" {
			started, err = start.StartOnce(ctx, run.uniqueKey(), importWorkflow[U]{Import: run})
		}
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

	retry, err := p.importRetryURL(req, run.Origin, run.ID)
	if err != nil {
		return err
	}

	return followRun(req, followedRun{
		Import:  run.ID,
		Run:     string(started.ID),
		Label:   p.trans(req, "imports.progress", map[string]string{"label": label}),
		Records: int64(run.Rows),
		Retry:   retry,
	})
}

func (p *Panel[U]) importRetryURL(ctx context.Context, at origin, id string) (string, error) {
	return urls.Route(ctx, p.transferRoute(at, importsRoute+".retry"), at.routeParams("import", id)...)
}

// Each step is recorded, so the run resumes at the batch it waited for, and the files go last, once the user is told.
type importWorkflow[U auth.Authenticatable] struct {
	Import queuedImport `json:"import"`
}

// WorkflowName names the workflow for the panel's user type. The run's
// resource and relation are its attributes.
func (importWorkflow[U]) WorkflowName() string { return "halogen.import:" + userTypeName[U]() }

// Resource returns the slug of the resource that the run imports into.
func (w importWorkflow[U]) Resource() string { return w.Import.Origin.Resource }

// Tokens returns the tokens of the run's batches, which it claims at its
// start.
func (w importWorkflow[U]) Tokens() []string { return w.Import.tokens() }

// Handle runs the import's steps.
func (w importWorkflow[U]) Handle(run *workflow.Run) error {
	im := &w.Import
	run.SetAttribute(importAttribute, im.ID)
	run.SetAttribute(importRowsAttribute, strconv.Itoa(im.Rows))
	run.SetAttribute(importFilesAttribute, im.work())
	run.SetAttribute(importListAttribute, im.uniqueKey())
	batches, err := run.Step("plan", func(context.Context) ([][2]int, error) { return im.batches(), nil })
	if err != nil {
		return err
	}
	for n, chunks := range batches {
		batch, err := run.Step(fmt.Sprintf("dispatch batch %d", n), func(ctx context.Context) (queue.BatchID, error) {
			batch, err := dispatchImportBatch[U](ctx, run.ID(), im, n, chunks)
			return batch, stepError(err)
		})
		if err != nil {
			return err
		}
		if err := awaitImportBatch(run, im, n, batch); err != nil {
			return err
		}
		err = run.Do(fmt.Sprintf("complete batch %d", n), func(ctx context.Context) error {
			return stepError(completeImportBatch[U](ctx, run.ID(), im, chunks))
		})
		if err != nil {
			return err
		}
	}
	if err := run.Do("finish", func(ctx context.Context) error { return stepError(finishQueuedImport[U](ctx, im)) }); err != nil {
		return err
	}

	return run.Do("forget", im.forget)
}

// Failed tells the user who started the import that it stopped. The rows
// written before it stopped stay written, and the import's files and the
// record of its rows stay until the panel's prune deletes them past its
// ExportsRetention, so that "Try again" resumes it while they are kept.
func (w importWorkflow[U]) Failed(ctx context.Context, _ error) error {
	im := &w.Import
	user, err := importUser[U](ctx, im)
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

	return p.notifyQueued(req, notification)
}

// The last chunk's progress comes before the run finishes, so its end is told too.
func (p *Panel[U]) importListeners() []laravel.Listener {
	return []laravel.Listener{
		laravel.Listen(func(ctx context.Context, e workflow.RunCompleted) error {
			p.importEnded(ctx, e.Workflow)
			return nil
		}),
		laravel.Listen(func(ctx context.Context, e workflow.RunFailed) error {
			p.importEnded(ctx, e.Workflow)
			return nil
		}),
	}
}

func (p *Panel[U]) importEnded(ctx context.Context, name string) {
	started, ok := log.Hidden[importStart](ctx, importMarker)
	if !ok || started.Panel != p.id || name != (importWorkflow[U]{}).WorkflowName() {
		return
	}
	p.announceRun(ctx, started.Owner, started.Import)
}

func importUser[U auth.Authenticatable](ctx context.Context, im *queuedImport) (*U, error) {
	user, err := model.Find[U](ctx, im.Origin.Owner)
	if err != nil {
		return nil, err
	}

	return &user, nil
}

func dispatchImportBatch[U auth.Authenticatable](ctx context.Context, id workflow.RunID, im *queuedImport, n int, chunks [2]int) (queue.BatchID, error) {
	user, err := importUser[U](ctx, im)
	if err != nil {
		return "", err
	}
	jobs := make([]any, 0, chunks[1]-chunks[0])
	for chunk := chunks[0]; chunk < chunks[1]; chunk++ {
		jobs = append(jobs, importChunk[U]{Import: *im, Chunk: chunk, Run: id, User: user})
	}

	return queue.NewBatch(jobs...).
		Name(im.batchName()).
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
func completeImportBatch[U auth.Authenticatable](ctx context.Context, id workflow.RunID, im *queuedImport, chunks [2]int) error {
	disk := im.storage().Use(ctx)
	var user *U
	for chunk := chunks[0]; chunk < chunks[1]; chunk++ {
		done, err := disk.Exists(ctx, im.resultFile(chunk))
		switch {
		case err != nil:
			return err
		case done:
			continue
		case user == nil:
			if user, err = importUser[U](ctx, im); err != nil {
				return err
			}
		}
		if err := runImportChunk(ctx, id, im, chunk, user); err != nil {
			return err
		}
	}

	return nil
}

func runImportChunk[U auth.Authenticatable](ctx context.Context, id workflow.RunID, im *queuedImport, chunk int, user *U) error {
	info, found, err := workflow.Find(ctx, id)
	if err != nil {
		return err
	}
	if found && info.Status == workflow.Cancelled {
		return nil
	}
	p, resource, ctx, err := resume(ctx, im.Origin, user)
	if err != nil {
		return err
	}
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
	p.progressed(ctx, user, im.ID)

	return nil
}

func finishQueuedImport[U auth.Authenticatable](ctx context.Context, im *queuedImport) error {
	user, err := importUser[U](ctx, im)
	if err != nil {
		return err
	}
	p, resource, ctx, err := resume(ctx, im.Origin, user)
	if err != nil {
		return err
	}

	return resource.finishImport(ctx, p, im)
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
func (importChunk[U]) JobName() string { return "halogen.imports.chunk:" + userTypeName[U]() }

// JobOptions runs the job once at most: a job reclaimed from a stopped
// worker fails rather than running again, and the run's complete batch step
// writes what it left, skipping the rows that it wrote.
func (importChunk[U]) JobOptions() queue.Options {
	return queue.Options{Tries: 1}
}

// Handle writes the chunk's rows.
func (j importChunk[U]) Handle(ctx context.Context) error {
	return jobError(runImportChunk(ctx, j.Run, &j.Import, j.Chunk, j.User))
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
	if err != nil || found && info.Status != workflow.Cancelled {
		return err
	}

	return j.Import.forget(ctx)
}

// importRun is the run of an import, as its attributes find it.
type importRun struct {
	id     workflow.RunID
	status workflow.Status
	rows   int64
	files  string
}

func findImportRun(ctx context.Context, id string) (importRun, bool, error) {
	runs, err := workflow.Runs(ctx, workflow.Filter{Attributes: map[string]string{importAttribute: id}, Limit: 1})
	if err != nil || len(runs) == 0 {
		return importRun{}, false, err
	}
	rows, _ := strconv.ParseInt(runs[0].Attributes[importRowsAttribute], 10, 64)

	return importRun{id: runs[0].ID, status: runs[0].Status, rows: rows, files: runs[0].Attributes[importFilesAttribute]}, true, nil
}
