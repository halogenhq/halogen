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
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// importedRowsTable is the table where each row of a queued import is
// recorded, by the import's import_id and the row's line below the file's
// header from 0, in the transaction that writes the row, so that a chunk
// that runs again skips the rows that it wrote. The application's migration
// creates it.
const importedRowsTable = "imported_rows"

// importBatchChunks is how many of an import's chunks one batch runs. The
// run waits once for each batch, so that an import of many chunks waits a
// few times rather than once for each chunk.
const importBatchChunks = 10

// importBatchCheck is how long an import's run waits for a batch's callback
// before it reads the batch itself: the queue runs a callback once and only
// logs its error, so a callback that failed leaves a batch that finished
// without resuming the run.
const importBatchCheck = 10 * time.Minute

// importMarker is the hidden context value of an import's run, which names
// its panel, its user and the import, whose end their pages hear of.
const importMarker = "halogen.import"

// importStart is what importMarker holds.
type importStart struct {
	Panel  string `json:"panel"`
	Owner  string `json:"owner"`
	Import string `json:"import"`
}

// importProgressKey is the cache key of the count of the rows of the
// import id that its jobs went through.
func importProgressKey(id string) string {
	return "halogen.import-progress." + id
}

// batches returns the chunks of each of the import's batches, in order, as
// [first, end) ranges of at most importBatchChunks each.
func (i *queuedImport) batches() [][2]int {
	var batches [][2]int
	for first := 0; first < i.Chunks; first += importBatchChunks {
		batches = append(batches, [2]int{first, min(first+importBatchChunks, i.Chunks)})
	}

	return batches
}

// batchToken is the token that the import's batch n resumes once each of its
// jobs has run.
func (i *queuedImport) batchToken(n int) workflow.Token[bool] {
	return workflow.Token[bool]("halogen.import." + i.ID + ".batch." + strconv.Itoa(n))
}

// tokens returns the tokens of the import's batches, which its run claims
// at its start, so that a batch that finishes before the run waits for it
// isn't lost.
func (i *queuedImport) tokens() []string {
	tokens := make([]string, len(i.batches()))
	for n := range tokens {
		tokens[n] = string(i.batchToken(n))
	}

	return tokens
}

// batchName names each of the import's batches, halogen.import.{resource},
// or halogen.import.{resource}.{relation} for a relation manager's.
func (i *queuedImport) batchName() string {
	name := "halogen.import." + i.Origin.Resource
	if i.Origin.Relation != "" {
		name += "." + i.Origin.Relation
	}

	return name
}

// uniqueKey keeps one import of a user's into a list or a relation manager,
// under one panel and tenant, running at a time.
func (i *queuedImport) uniqueKey() string {
	return "halogen.import." + files.Owner(i.Origin.Owner) + "." + i.Origin.path()
}

// storage returns the disk that the import keeps its files on.
func (i *queuedImport) storage() files.Storage {
	return files.Storage{Disk: i.Disk}
}

// chunkFile and resultFile are the paths of the rows of the import's chunk
// and of the rows of it that failed, which mark it done.
func (i *queuedImport) chunkFile(chunk int) string {
	return fmt.Sprintf("%s/%06d.json", i.work(), chunk)
}

func (i *queuedImport) resultFile(chunk int) string {
	return fmt.Sprintf("%s/%06d.result", i.work(), chunk)
}

// chunkRows returns how many rows the import's chunk holds.
func (i *queuedImport) chunkRows(chunk int) int {
	return min(i.ChunkSize, i.Rows-chunk*i.ChunkSize)
}

// forget deletes the import's work files, the record of its rows and the
// count of its progress, as a run that finished, that was cancelled or that
// another import of the user's kept from starting leaves them.
func (i *queuedImport) forget(ctx context.Context) error {
	if err := i.storage().Use(ctx).DeleteDirectory(ctx, i.work()); err != nil {
		return err
	}
	if _, err := db.Table(importedRowsTable).Where("import_id", "=", i.ID).Delete(ctx); err != nil {
		return err
	}

	return cache.Forget(ctx, importProgressKey(i.ID))
}

// importOfWorkFile returns the ID of the import that a work file at path
// belongs to, {directory}/imports/{id}/{file}, as work names its directory.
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

// pruneImportedRows deletes the record of the rows of the panel's imports
// among imports, whose work files its prune found, that started more than
// its ExportsRetention ago, which a run that failed keeps for
// workflow:retry, in an application whose migration created
// importedRowsTable. Another panel's imports keep theirs for as long as
// that panel's retention says.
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

// startImport starts the durable run of run as the user of req, unique to
// the user and the list or the relation manager, and follows it among the
// user's runs, labelled label. An import of the user's that still runs
// there keeps it from starting: its files go, and the file is refused with
// a 422.
func startImport[U auth.Authenticatable](req *web.Request, p *Panel[U], run queuedImport, label string) error {
	start := workflow.Attribute("resource", run.Origin.Resource)
	if run.Origin.Relation != "" {
		start = start.Attribute("relation", run.Origin.Relation)
	}
	for _, token := range run.tokens() {
		start = start.ClaimToken(token)
	}
	marked := log.WithHidden(req, importMarker, importStart{Panel: run.Origin.Panel, Owner: run.Origin.Owner, Import: run.ID})
	started, err := start.StartOnce(marked, run.uniqueKey(), importWorkflow[U]{Import: run})
	if err != nil {
		return err
	}
	if started.Outcome == workflow.StartedExisting {
		if err := run.forget(req); err != nil {
			return err
		}
		return refuseFile(p.trans(req, "imports.file.running", nil))
	}

	return followRun(req, followedRun{
		Import:  run.ID,
		Run:     string(started.ID),
		Label:   p.trans(req, "imports.progress", map[string]string{"label": label}),
		Records: int64(run.Rows),
	})
}

// importWorkflow is the durable run of a queued import:
//
//  1. plan: the import's chunks, in batches of at most importBatchChunks;
//  2. for each batch, dispatch batch {n} queues a job for each of its
//     chunks, whose batch's callback resumes the run's token for the batch,
//     which the run waits for, reading the batch itself each
//     importBatchCheck that no callback resumes it (check batch {n} #{k}),
//     and complete batch {n} then writes, in the run, each chunk whose job
//     stopped before it finished;
//  3. finish writes the file of the failed rows and notifies the user who
//     started the import, keeping the files until it has, so that a
//     notification that fails sends again from them;
//  4. forget deletes the import's work files, the record of its rows and
//     the count of its progress.
//
// A worker that stops mid-run leaves the run where it was: the next advance
// replays the recorded steps and goes on from the pending batch, and a
// chunk that runs again skips the rows that it wrote. A user who lost access
// to the panel, the tenant or the import fails the run at once.
// workflow:cancel stops the run and its jobs, and workflow:retry resumes a
// failed run from the step that failed.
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
// record of its rows stay, so that workflow:retry resumes it, until the
// panel's prune deletes them past its ExportsRetention.
func (w importWorkflow[U]) Failed(ctx context.Context, _ error) error {
	user, err := importUser[U](ctx, &w.Import)
	if err != nil {
		return err
	}
	p, req, err := restoreRequest(ctx, w.Import.Origin, user)
	if err != nil {
		return err
	}
	notification := NewNotification(p.trans(req, "imports.failed.title", nil)).
		Body(p.trans(req, "imports.failed.body", nil)).
		Status(schema.StatusDanger)

	return p.notifyQueued(req, notification)
}

// importListeners returns the listeners that tell the pages of the user
// who started one of the panel's imports that its run completed or failed,
// once its status is stored: the last chunk's progress comes before the
// run finishes, so the pages would show it running at 100% until the next
// visit.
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

// importEnded tells the pages of the user who started the import whose
// run, of the workflow named name, ended on ctx, which carries the run's
// context values, when the import is the panel's.
func (p *Panel[U]) importEnded(ctx context.Context, name string) {
	started, ok := log.Hidden[importStart](ctx, importMarker)
	if !ok || started.Panel != p.id || name != (importWorkflow[U]{}).WorkflowName() {
		return
	}
	p.announceRun(ctx, started.Owner, started.Import)
}

// importUser returns the user who started the import.
func importUser[U auth.Authenticatable](ctx context.Context, im *queuedImport) (*U, error) {
	user, err := model.Find[U](ctx, im.Origin.Owner)
	if err != nil {
		return nil, err
	}

	return &user, nil
}

// dispatchImportBatch queues a job for each chunk of the import's batch n,
// for the run whose ID is id, in a batch whose callback resumes the run,
// and returns the batch's ID.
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
		Finally(importBatchFinished{Import: *im, Batch: n}).
		Dispatch(ctx)
}

// awaitImportBatch waits until the import's batch n, whose ID is batch, has
// run: its callback resumes the batch's token, and once importBatchCheck
// passes with no resume, the run reads the batch and goes on when it
// finished, or is gone, as after queue:prune-batches, and waits again
// otherwise. The token's inbox keeps a resume that arrives while the run
// reads the batch.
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

// completeImportBatch writes, in the run whose ID is id, each chunk of
// chunks whose job stopped before it finished, such as on a worker that
// stopped: each skips the rows that it wrote before.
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

// runImportChunk writes the rows of the import's chunk as user, for the run
// whose ID is id, once the panel admits them still, they may still access
// the tenant and the policy lets them import, then counts its rows towards
// the import's progress. A cancelled run writes nothing more.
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
	if err := resource.importChunk(ctx, p, im, chunk); err != nil {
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

// finishQueuedImport writes the file of the import's failed rows and tells
// the user who started it how it went.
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

// importChunk is the job that writes one chunk of an import's rows, for
// its workflow's run.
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

// importBatchFinished is the callback of a batch of an import, which
// resumes the run that waits for it, or, once the run is gone, as after
// it was cancelled, deletes the import's files.
type importBatchFinished struct {
	Import queuedImport `json:"import"`
	Batch  int          `json:"batch"`
}

// Resource returns the slug of the resource that the batch imports into.
func (j importBatchFinished) Resource() string { return j.Import.Origin.Resource }

// JobName names the callback.
func (importBatchFinished) JobName() string { return "halogen.imports.batch-finished" }

// Finally resumes the run's token for the batch.
func (j importBatchFinished) Finally(ctx context.Context) error {
	resumed, err := workflow.Resume(ctx, j.Import.batchToken(j.Batch), true)
	if err != nil || resumed != workflow.ResumeNotFound {
		return err
	}

	return j.Import.forget(ctx)
}
