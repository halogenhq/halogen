package halogen

import (
	"bufio"
	"context"
	"crypto/sha256"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"iter"
	"net/http"
	"net/url"
	"path"
	"slices"
	"strconv"
	"strings"
	"time"

	"github.com/oklog/ulid/v2"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/inertia"
	"go.laravel.com/queue"
	"go.laravel.com/rate"
	"go.laravel.com/schedule"
	"go.laravel.com/storage"
	"go.laravel.com/str"
	"go.laravel.com/task"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialogoptions"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Files are kept by user, panel, tenant and resource.
const filesDirectory = "halogen-files"

const defaultExportsRetention = 7 * 24 * time.Hour

const (
	finishTries   = 3
	finishBackoff = time.Minute
)

const exportStreamLifetime = 5 * time.Minute

// Of two clicks on Export at once, or this long apart, the first alone
// queues the list.
const exportStartLock = 10 * time.Second

// ExportRangeRows is how many records each job of a queued export writes:
// the plan freezes the list's keys in ranges of at most this many.
const ExportRangeRows = 10_000

// exportPlanTimeout is how long the plan of a queued export may read the
// list's keys for.
const exportPlanTimeout = 30 * time.Minute

const exportRangeTimeout = 5 * time.Minute

const exportChunk = 500

// A minute, for one user.
var exportLimit = rate.PerMinute(10)

type exportBody struct {
	Query   string   `json:"query,omitzero"`
	Columns []string `json:"columns,omitzero"`
	Format  string   `json:"format,omitzero"`
	Keys    []string `json:"keys,omitzero"`
	Except  []string `json:"except,omitzero"`
}

type exportRequest struct {
	Query   string   `json:"query,omitzero"`
	Columns []string `json:"columns,omitzero"`
	Format  string   `json:"format,omitzero"`
	Keys    []string `json:"keys,omitzero"`
	Except  []string `json:"except,omitzero"`
	// The valid options, as chosenOptions returns them.
	Options jsontext.Value `json:"options,omitzero"`
}

type pendingStream struct {
	Origin  origin        `json:"origin"`
	Request exportRequest `json:"request"`
}

// The columns stay as the request resolved them, so that each job writes the same ones.
type queuedExport struct {
	ID        string        `json:"id"`
	Origin    origin        `json:"origin"`
	Request   exportRequest `json:"request"`
	Columns   []string      `json:"columns"`
	Extension string        `json:"extension"`
	Ranges    int           `json:"ranges"`
	Rows      int           `json:"rows"`
}

func (e *queuedExport) work() string {
	return e.Origin.directory() + "/" + e.ID
}

func (e *queuedExport) file() string {
	return e.Origin.directory() + "/" + e.ID + "." + e.Extension
}

func (e *queuedExport) part(index int) string {
	return fmt.Sprintf("%s/%06d.part", e.work(), index)
}

func (e *queuedExport) rows(ctx context.Context, disk *storage.Disk) iter.Seq2[[]bind.ExportCell, error] {
	return func(yield func([]bind.ExportCell, error) bool) {
		for i := range e.Ranges {
			for cells, err := range e.partRows(ctx, disk, i) {
				if !yield(cells, err) || err != nil {
					return
				}
			}
		}
	}
}

func (e *queuedExport) partRows(ctx context.Context, disk *storage.Disk, index int) iter.Seq2[[]bind.ExportCell, error] {
	return func(yield func([]bind.ExportCell, error) bool) {
		file, err := disk.ReadStream(ctx, e.part(index))
		if err != nil {
			yield(nil, err)
			return
		}
		defer func() { _ = file.Close() }()
		part := jsontext.NewDecoder(bufio.NewReaderSize(file, 64<<10))
		for {
			cells, err := bind.ReadCells(part, len(e.Columns))
			if errors.Is(err, io.EOF) || !yield(cells, err) || err != nil {
				return
			}
		}
	}
}

// The policy is checked before anything else is read.
func (r *resource) storeExport(p *panel, req *web.Request) *web.Response {
	if err := r.authorizeExport(req); err != nil {
		return web.Fail(err)
	}
	if r.resolved.export == nil {
		return web.Abort(http.StatusNotFound)
	}
	if asked := p.optionsAsked(req, r.resolved.export.Options); asked != nil {
		return asked
	}
	sent, err := req.Bind[exportBody]()
	if err != nil {
		return web.Fail(err)
	}
	body := exportRequest{Query: sent.Query, Columns: sent.Columns, Format: sent.Format, Keys: sent.Keys, Except: sent.Except}
	if most := r.resolved.list.Schema.MaxSelectableRecords; int64(len(body.Keys)) > most || int64(len(body.Except)) > most {
		return web.Abort(http.StatusUnprocessableEntity)
	}
	at, listQuery := r.listOrigin(req, p), body.Query
	if at.Relation != "" {
		body.Query = namespacedQuery(body.Query, at.Relation)
		if page, _ := url.ParseQuery(listQuery); page.Has("locale") {
			body.Query += "&" + url.Values{"locale": page["locale"]}.Encode()
		}
	}
	req = req.WithContext(p.forms(req, body.Query))
	if _, err := rate.Attempt(req, "halogen.exports:"+files.Owner(auth.ID(req)), exportLimit); err != nil {
		return web.Fail(err)
	}
	values, err := validate.Values(req)
	if err != nil {
		return web.Fail(err)
	}
	if body.Options, err = chosenOptions(req, r.resolved.export.Options, values[dialogoptions.Member]); err != nil {
		return web.Fail(err)
	}
	sheet, format, err := r.chooseExport(req, p, body)
	if err != nil {
		return web.Fail(err)
	}
	keys, err := r.exportKeys(req, body, r.resolved.export.MaxRows+1)
	if err != nil {
		return web.Fail(err)
	}
	// A run of the queue tells its user where the file is by a notification, which only the first type of users that
	// share a store has.
	mayQueue := p.notifications.isOn()
	if (!r.resolved.export.Queued && format.IsStreamed() || !mayQueue) && len(keys) <= r.resolved.export.MaxRows {
		token := str.Random(40)
		pending := pendingStream{Origin: at, Request: body}
		if err := cache.Put(req, exportStreamKey(token), pending, exportStreamLifetime); err != nil {
			return web.Fail(err)
		}
		location, err := urls.TemporarySignedRoute(req, p.transferRoute(at, exportsRoute+".stream"), exportStreamLifetime, at.routeParams("token", token)...)
		if err != nil {
			return web.Fail(err)
		}
		return inertia.Location(location)
	}
	if !mayQueue {
		return r.refuseLongExport(p, req, at, body, listQuery)
	}
	lock := cache.Lock(exportStartKey(at, body), exportStartLock)
	first, err := lock.Acquire(req)
	if err != nil {
		return web.Fail(err)
	}
	if first {
		run := queuedExport{ID: str.ULID(), Origin: at, Request: body, Columns: sheet.Names(), Extension: format.Extension()}
		if err := r.startExport(req, p, run); err != nil {
			_, released := lock.Release(req)
			return web.Fail(errors.Join(err, released))
		}
	}

	return r.backFromExport(req, at, listQuery)
}

func (r *resource) startExport(req *web.Request, p *panel, run queuedExport) error {
	label := p.trans(req, "exports.dialog.heading", map[string]string{"label": r.labels.In(req).NavigationLabel})
	if err := p.followRun(req, run.Origin, followedRun{ID: run.ID, Kind: followedExport, Label: label}); err != nil {
		return err
	}
	if _, err := queue.Dispatch(req, p.jobs.exportPlan(run, p.users.Current(req))); err != nil {
		return errors.Join(err, p.unfollowRun(req, run.Origin, run.ID))
	}

	return nil
}

func (r *resource) refuseLongExport(p *panel, req *web.Request, at origin, body exportRequest, listQuery string) *web.Response {
	listing, err := r.exportListing(req, body)
	if err != nil {
		return web.Fail(err)
	}
	counting, span := newTrace(r, "export").span(req, "query")
	rows, err := listing.Matching().Count(counting)
	span.End()
	if err != nil {
		return web.Fail(err)
	}
	NewNotification(p.trans(req, "exports.too_many_rows.title", nil)).
		Body(p.trans(req, "exports.too_many_rows.body", map[string]string{"rows": strconv.Itoa(rows), "max": strconv.Itoa(r.resolved.export.MaxRows)})).
		Status(schema.StatusDanger).
		send(req)

	return r.backFromExport(req, at, listQuery)
}

func (r *resource) backFromExport(ctx context.Context, at origin, listQuery string) *web.Response {
	if at.Relation != "" {
		return web.Back()
	}

	return r.backToList(ctx, listQuery)
}

func (r *resource) backToList(ctx context.Context, query string) *web.Response {
	list, err := pageURL(ctx, r, "index", "")
	if err != nil {
		return web.Fail(err)
	}
	if query != "" {
		list += "?" + query
	}

	return web.Redirect(list)
}

func exportStreamKey(token string) string { return "halogen.exports.stream:" + token }

func exportStartKey(at origin, body exportRequest) string {
	asked := sha256.Sum256(fmt.Appendf(nil, "%q\x00%q", []string{at.Panel, at.TenantKey, at.Resource, at.Parent, at.Record, at.Relation, at.Owner}, body))

	return fmt.Sprintf("halogen.exports.start:%x", asked)
}

func (r *resource) chooseExport(ctx context.Context, p *panel, body exportRequest) (bind.Sheet, bind.ExportFormat, error) {
	format, ok := r.resolved.export.Format(body.Format)
	if !ok {
		return nil, nil, refusedInput("format", p.trans(ctx, "exports.format.unknown", nil))
	}
	sheet, err := r.userSheet(ctx, body.Options)
	if err != nil {
		return nil, nil, err
	}
	chosen, unknown, ok := sheet.Select(body.Columns)
	switch {
	case unknown != "":
		return nil, nil, refusedInput("columns", p.trans(ctx, "exports.columns.unknown", map[string]string{"column": unknown}))
	case !ok:
		return nil, nil, refusedInput("columns", p.trans(ctx, "exports.columns.required", nil))
	}

	return chosen, format, nil
}

func (r *resource) userSheet(ctx context.Context, options jsontext.Value) (bind.Sheet, error) {
	seen, err := r.tableFor(ctx)
	if err != nil {
		return nil, err
	}
	table, err := bind.AdjustTable(ctx, r.resolved.list.Adjustments, r.resolved.declared.Table)
	if err != nil {
		return nil, err
	}

	export, err := exportWith(r.resolved.export, options)
	if err != nil {
		return nil, err
	}

	locales, _ := bind.ContentLocalesOf(ctx)

	return export.Sheet(seen.withheld.Table(table).Columns, export.Labels(ctx), seen.hidden).InLocales(seen.list.Translatable, locales.Available), nil
}

func (r *resource) exportKeys(ctx context.Context, body exportRequest, limit int) ([]any, error) {
	listing, err := r.exportListing(ctx, body)
	if err != nil {
		return nil, err
	}
	ctx, span := newTrace(r, "export").span(ctx, "query")
	defer span.End()

	return listing.Keys(ctx, limit)
}

func (r *resource) exportListing(ctx context.Context, body exportRequest) (bind.Listing, error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return bind.Listing{}, err
	}
	list := table.list
	query := table.sorted(bind.ParseQuery(body.Query, list))
	scoped, err := r.onLayout(ctx, r.listScope(ctx, query), list, query)
	if err != nil {
		return bind.Listing{}, err
	}
	if body.Keys != nil {
		scoped = scoped.WhereIn(r.resolved.routeKey, body.Keys)
	}
	if len(body.Except) > 0 {
		scoped = scoped.WhereNotIn(r.resolved.routeKey, body.Except)
	}

	return bind.List(ctx, scoped, list, query, r.resolved.keyColumn, r.totals(ctx, list.Aggregates))
}

// A record that left the list since its key was read, as one deleted or out of the export's filters, is left out.
func (r *resource) exportRows(ctx context.Context, sheet bind.Sheet, body exportRequest, keys []any) iter.Seq2[[]bind.ExportCell, error] {
	return func(yield func([]bind.ExportCell, error) bool) {
		table, err := r.tableFor(ctx)
		if err != nil {
			yield(nil, err)
			return
		}
		listing, err := r.exportListing(ctx, body)
		if err != nil {
			yield(nil, err)
			return
		}
		list := table.list
		aggregates := slices.Concat(list.Aggregates, r.resolved.export.Aggregates)
		totals := r.totals(ctx, aggregates)
		matching := bind.WithAggregates(listing.Matching(), r.resolved.export.Aggregates, totals)
		loaded := list.Relations(table.sorted(bind.ParseQuery(body.Query, list)))
		for _, relation := range r.resolved.export.Relations {
			if !slices.Contains(loaded, relation) {
				loaded = append(loaded, relation)
				matching = matching.With(relation)
			}
		}
		reader := sheet.Reader(ctx, list, aggregates, i18n.Timezone(ctx))
		for chunk := range slices.Chunk(keys, exportChunk) {
			reading, span := newTrace(r, "export").span(ctx, "query")
			records, err := matching.WhereIn(r.resolved.keyColumn, chunk).Get(reading)
			span.End()
			if err != nil {
				yield(nil, err)
				return
			}
			if err := r.loadAggregates(ctx, records, aggregates, totals.Values); err != nil {
				yield(nil, err)
				return
			}
			if err := r.keepShown(ctx, records, loaded); err != nil {
				yield(nil, err)
				return
			}
			rows := make(map[string][]bind.ExportCell, len(records))
			for _, record := range records {
				key, err := reader.Key(record, r.resolved.keyColumn)
				if err == nil {
					rows[key], err = reader.Cells(ctx, record)
				}
				if err != nil {
					yield(nil, err)
					return
				}
			}
			for _, key := range chunk {
				if cells, ok := rows[fmt.Sprint(key)]; ok && !yield(cells, nil) {
					return
				}
			}
		}
	}
}

func keyOf(value jsontext.Value) string {
	if kind := value.Kind(); kind != '"' && kind != 'n' {
		return string(value)
	}
	var text string
	_ = json.Unmarshal(value, &text)

	return text
}

func (r *resource) streamExport(p *panel, req *web.Request) *web.Response {
	if !req.HasValidSignature() {
		return web.Abort(http.StatusForbidden)
	}
	if r.resolved.export == nil {
		return web.Abort(http.StatusNotFound)
	}
	key := exportStreamKey(req.PathValue("token"))
	pending, ok, err := cache.Get[pendingStream](req, key)
	switch {
	case err != nil:
		return web.Fail(err)
	case !ok || pending.Origin.withoutLocale() != r.listOrigin(req, p).withoutLocale():
		return web.Abort(http.StatusNotFound)
	}
	if err := claimOnce(req, key, exportStreamLifetime); err != nil {
		return web.Fail(err)
	}
	if err := r.authorizeExport(req); err != nil {
		return web.Fail(err)
	}
	req = req.WithContext(p.forms(req, pending.Request.Query))
	sheet, format, err := r.chooseExport(req, p, pending.Request)
	if err != nil {
		return web.Fail(err)
	}
	keys, err := r.exportKeys(req, pending.Request, r.resolved.export.MaxRows)
	if err != nil {
		return web.Fail(err)
	}
	headers, protected := sheet.Headers()
	dispatch(r.logged(req), ExportDownloaded{Panel: p.path, Resource: r.listPath(), Actor: auth.ID(req)})

	return web.StreamDownload(pending.Origin.fileName()+"."+format.Extension(), func(w io.Writer) error {
		ctx, cancel := context.WithTimeout(req, r.resolved.export.Timeout)
		defer cancel()
		return format.Write(w, headers, protected, r.exportRows(ctx, sheet, pending.Request, keys))
	}).WithHeader("Content-Type", format.ContentType())
}

func (r *resource) downloadExport(p *panel, req *web.Request) *web.Response {
	if r.resolved.export == nil {
		return web.Abort(http.StatusNotFound)
	}
	name := req.PathValue("file")
	id, extension, ok := strings.Cut(name, ".")
	format := slices.IndexFunc(r.resolved.export.Formats, func(format bind.ExportFormat) bool { return format.Extension() == extension })
	if !ok || len(id) != 26 || !isAlphanumeric(id) || format < 0 {
		return web.Abort(http.StatusNotFound)
	}
	if err := r.authorizeExport(req); err != nil {
		return web.Fail(err)
	}
	if expired := p.expired(req, id); expired != nil {
		return expired
	}
	at := r.listOrigin(req, p)
	disk, path := r.exportFiles(p).Use(req), at.directory()+"/"+name
	exists, err := disk.Exists(req, path)
	if err != nil {
		return web.Fail(err)
	}
	if !exists {
		return web.Abort(http.StatusNotFound)
	}
	dispatch(r.logged(req), ExportDownloaded{Panel: p.path, Resource: r.listPath(), Actor: auth.ID(req), File: name})

	return web.DiskDownload(disk, path, at.fileName()+"."+extension).WithHeader("Content-Type", r.resolved.export.Formats[format].ContentType())
}

// ExportsRetention keeps the files of queued exports and imports, the
// downloads that their notifications link to and the rows that an import
// failed on, for retention rather than a week, as in
// ExportsRetention(30 * 24 * time.Hour). A download of an older file
// answers that it expired, even before Prune deletes it. A retention that
// isn't positive fails the panel's boot.
func (p *Panel[U]) ExportsRetention(retention time.Duration) *Panel[U] {
	p.engine.checks.sets("ExportsRetention")
	if retention <= 0 {
		p.engine.checks.problem(fmt.Errorf("the exports' retention %s isn't positive", retention))
	}
	p.engine.exportsRetention = retention

	return p
}

func (p *panel) retention() time.Duration {
	if p.exportsRetention == 0 {
		return defaultExportsRetention
	}

	return p.exportsRetention
}

// Inertia's error page shows a 410 by its reason alone, so the panel renders its own.
func (p *panel) expired(ctx context.Context, id string) *web.Response {
	if !p.isExpired(ctx, id) {
		return nil
	}

	return inertia.RenderPage(pages.Error{Error: schema.PageError{Status: http.StatusGone, Message: p.expiredMessage(ctx)}}).
		WithStatus(http.StatusGone)
}

// isExpired reports whether the panel keeps the file named id, a ULID of when it was written, no longer.
func (p *panel) isExpired(ctx context.Context, id string) bool {
	written, err := ulid.Parse(id)

	return err == nil && date.Now(ctx).Sub(written.Timestamp()) > p.retention()
}

func (p *panel) expiredMessage(ctx context.Context) string {
	days := (p.retention() + 24*time.Hour - 1) / (24 * time.Hour)

	return p.trans(ctx, "exports.expired", map[string]string{"days": strconv.FormatInt(int64(days), 10)})
}

// Prune deletes the panel's stale files and returns how many it deleted:
// the uploads that no save took within their day, and the files of queued
// exports and imports last written more than its ExportsRetention ago, on
// the panel's files disk and each disk that an export's or an import's
// FileDisk names, with the record of the rows of its imports that started
// as long ago. It deletes the discussions' messages of the records that no
// longer exist, the collaborative drafts left idle past their retention, and
// the access tokens and OAuth codes that expired or were revoked more than a
// day ago, too, and runs what OnPrune added. A part that fails leaves the
// others to run, and the error joins each one's. The panel runs it every hour
// on the application's schedule, and halogen:prune at once.
func (p *Panel[U]) Prune(ctx context.Context) (int, error) {
	return p.engine.Prune(ctx, func(string, int64) {})
}

// Prune calls deleted with the count of each part of OnPrune's.
func (p *panel) Prune(ctx context.Context, deleted func(name string, count int64)) (int, error) {
	count, err := files.Prune(ctx, p.files())
	failed := []error{err}
	disks := []string{p.filesDisk}
	for _, resource := range p.resources {
		for _, disk := range resource.transferDisks() {
			if !slices.Contains(disks, disk[1]) {
				disks = append(disks, disk[1])
			}
		}
	}
	var storages []files.Storage
	var directories [][]string
	var imports []string
	for _, disk := range disks {
		storage := files.Storage{Disk: disk}
		owned, err := p.transferDirectories(ctx, storage)
		if err != nil {
			failed = append(failed, err)
			continue
		}
		found, err := importsIn(ctx, storage, owned)
		if err != nil {
			failed = append(failed, err)
			continue
		}
		storages, directories, imports = append(storages, storage), append(directories, owned), append(imports, found...)
	}
	// The receipts go first: the work files are how the panel tells its own
	// imports from another panel's, so they stay while the receipts do.
	if err := p.pruneImportedRows(ctx, imports); err != nil {
		failed = append(failed, err)
	} else {
		for i, storage := range storages {
			for _, directory := range directories[i] {
				pruned, err := files.PruneOlder(ctx, storage, directory, p.retention())
				count += pruned
				failed = append(failed, err)
			}
		}
	}
	failed = append(failed, p.pruneDiscussions(ctx), p.pruneDrafts(ctx), p.pruneCredentials(ctx), p.pruneConversations(ctx), p.pruneActivity(ctx), p.pruneExtensions(ctx, deleted))

	return count, errors.Join(failed...)
}

// Panels may share the disk, so each reads only its own directories.
func (p *panel) transferDirectories(ctx context.Context, storage files.Storage) ([]string, error) {
	disk := storage.Use(ctx)
	var directories []string
	for owner, err := range disk.Directories(ctx, filesDirectory) {
		if err != nil {
			return nil, err
		}
		for directory, err := range disk.Directories(ctx, owner) {
			if err != nil {
				return nil, err
			}
			if isPanelDirectory(path.Base(directory), p.id) {
				directories = append(directories, directory)
			}
		}
	}

	return directories, nil
}

func importsIn(ctx context.Context, storage files.Storage, directories []string) ([]string, error) {
	disk := storage.Use(ctx)
	var imports []string
	found := map[string]bool{}
	for _, directory := range directories {
		for file, err := range disk.AllFiles(ctx, directory) {
			if err != nil {
				return nil, err
			}
			if id, ok := importOfWorkFile(file); ok && !found[id] {
				found[id] = true
				imports = append(imports, id)
			}
		}
	}

	return imports, nil
}

func (p *panel) schedulePrune(app *laravel.Registrar) {
	app.Schedule(func(_ context.Context, s *schedule.Schedule) {
		s.Call("halogen:"+p.id+":prune", func(ctx context.Context) error {
			_, err := p.Prune(ctx, func(string, int64) {})
			return err
		}).Hourly().OnOneRunner().WithoutOverlappingFor(6 * time.Hour)
	})
}

func isAlphanumeric(text string) bool {
	for _, char := range text {
		if (char < '0' || char > '9') && (char < 'A' || char > 'Z') && (char < 'a' || char > 'z') {
			return false
		}
	}

	return true
}

func (r *resource) exportFiles(p *panel) files.Storage {
	if r.resolved.export != nil && r.resolved.export.Disk != "" {
		return files.Storage{Disk: r.resolved.export.Disk}
	}

	return p.files()
}

func (r *resource) planExport(ctx context.Context, p *panel, export *queuedExport) error {
	if err := r.authorizeExport(ctx); err != nil {
		return err
	}
	if _, err := r.frozenSheet(ctx, export); err != nil {
		return err
	}
	ctx, cancel := context.WithTimeout(p.forms(ctx, export.Request.Query), exportPlanTimeout)
	defer cancel()
	keys, err := r.exportKeys(ctx, export.Request, 0)
	if err != nil {
		return err
	}
	disk := r.exportFiles(p).Use(ctx)
	ranges := slices.Collect(slices.Chunk(keys, ExportRangeRows))
	if len(ranges) == 0 {
		ranges = [][]any{{}}
	}
	for i, keys := range ranges {
		encoded, err := json.Marshal(keys)
		if err != nil {
			return err
		}
		if err := disk.Put(ctx, fmt.Sprintf("%s/%06d.keys", export.work(), i), encoded); err != nil {
			return err
		}
	}
	export.Ranges, export.Rows = len(ranges), len(keys)

	return nil
}

func (r *resource) writeExportRange(ctx context.Context, p *panel, export *queuedExport, index int) error {
	if err := r.authorizeExport(ctx); err != nil {
		return err
	}
	sheet, err := r.frozenSheet(ctx, export)
	if err != nil {
		return err
	}
	disk := r.exportFiles(p).Use(ctx)
	frozen, err := disk.Get(ctx, fmt.Sprintf("%s/%06d.keys", export.work(), index))
	if err != nil {
		return err
	}
	var keys []jsontext.Value
	if err := json.Unmarshal(frozen, &keys); err != nil {
		return err
	}
	plain := make([]any, len(keys))
	for i, key := range keys {
		plain[i] = keyOf(key)
	}

	return writeStored(ctx, disk, export.part(index), func(w io.Writer) error {
		return writePart(w, r.exportRows(p.forms(ctx, export.Request.Query), sheet, export.Request, plain))
	})
}

func writePart(w io.Writer, rows iter.Seq2[[]bind.ExportCell, error]) error {
	part := jsontext.NewEncoder(w)
	for cells, err := range rows {
		if err != nil {
			return err
		}
		if err := bind.WriteCells(part, cells); err != nil {
			return err
		}
	}

	return nil
}

// writeStored stores the file that write writes at path on disk, as it's written.
func writeStored(ctx context.Context, disk *storage.Disk, path string, write func(w io.Writer) error) error {
	reader, writer := io.Pipe()

	return task.Run(ctx,
		func(context.Context) error {
			// A write that panics stores nothing.
			err := io.ErrUnexpectedEOF
			defer func() { _ = writer.CloseWithError(err) }()
			buffered := bufio.NewWriterSize(writer, 64<<10)
			if err = write(buffered); err == nil {
				err = buffered.Flush()
			}
			return err
		},
		func(ctx context.Context) error {
			err := disk.WriteStream(ctx, path, reader)
			_ = reader.CloseWithError(err)
			return err
		},
	)
}

// A 403 once the user lost a column, since the file would mix two sets of columns under one header.
func (r *resource) frozenSheet(ctx context.Context, export *queuedExport) (bind.Sheet, error) {
	sheet, err := r.userSheet(ctx, export.Request.Options)
	if err != nil {
		return nil, err
	}
	chosen, ok := sheet.Frozen(export.Columns)
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "the columns that the user may see changed during the export")
	}

	return chosen, nil
}

func (r *resource) finishExport(ctx context.Context, p *panel, export *queuedExport) error {
	if err := r.authorizeExport(ctx); err != nil {
		return err
	}
	sheet, err := r.frozenSheet(ctx, export)
	if err != nil {
		return err
	}
	at := slices.IndexFunc(r.resolved.export.Formats, func(format bind.ExportFormat) bool { return format.Extension() == export.Extension })
	if at < 0 {
		return web.Errorf(http.StatusNotFound, "the export no longer offers its format, %s", export.Extension)
	}
	format := r.resolved.export.Formats[at]
	disk := r.exportFiles(p).Use(ctx)
	headers, protected := sheet.Headers()
	// The plan's keys count the records that a range no longer found too.
	written := 0
	err = writeStored(ctx, disk, export.file(), func(w io.Writer) error {
		return format.Write(w, headers, protected, func(yield func([]bind.ExportCell, error) bool) {
			written = 0
			for cells, err := range export.rows(ctx, disk) {
				if err == nil {
					written++
				}
				if !yield(cells, err) {
					return
				}
			}
		})
	})
	if err != nil {
		return err
	}
	link, err := urls.Route(ctx, p.transferRoute(export.Origin, exportsRoute+".show"), export.Origin.routeParams("exports", "exports", "file", export.ID+"."+export.Extension)...)
	if err != nil {
		return err
	}
	notification := NewNotification(p.trans(ctx, "exports.completed.title", nil)).
		Body(p.transChoice(ctx, "exports.completed.body", written)).
		Status(schema.StatusSuccess).
		Actions(NewNotificationAction(p.trans(ctx, "exports.completed.download", nil)).URL(link).OpenURLInNewTab().MarkAsRead())
	if err := p.tellRun(ctx, export.Origin, export.ID, notification); err != nil {
		return err
	}
	// The user has their file, and the panel's prune deletes what stays of its parts.
	if err := disk.DeleteDirectory(ctx, export.work()); err != nil {
		laravel.Report(ctx, err)
	}

	return nil
}

func failExport(ctx context.Context, p *panel, resource *resource, export *queuedExport) error {
	notification := NewNotification(p.trans(ctx, "exports.failed.title", nil)).
		Body(p.trans(ctx, "exports.failed.body", nil)).
		Status(schema.StatusDanger)
	if err := p.tellRun(ctx, export.Origin, export.ID, notification); err != nil {
		return err
	}
	// Last, since the disk may be what failed.
	disk := resource.exportFiles(p).Use(ctx)
	if err := errors.Join(disk.DeleteDirectory(ctx, export.work()), disk.Delete(ctx, export.file())); err != nil {
		laravel.Report(ctx, err)
	}

	return nil
}

func (e *queuedExport) plan(ctx context.Context, user auth.Authenticatable) error {
	p, resource, ctx, err := resume(ctx, e.Origin, user, bind.BuiltinExport)
	if err != nil {
		return jobError(err)
	}
	p.beginRun(ctx, e.Origin, e.ID)
	// An earlier try queued the ranges.
	if isPlanned, err := p.hasBatch(ctx, e.Origin, e.ID); err != nil || isPlanned {
		return err
	}
	if err := resource.planExport(ctx, p, e); err != nil {
		return jobError(err)
	}
	ranges := make([]any, e.Ranges)
	for i := range ranges {
		ranges[i] = p.jobs.exportRange(*e, i, user)
	}
	done := p.jobs.exportDone(*e, user)
	batch, err := queue.NewBatch(ranges...).Name(e.Origin.batchName("export")).Then(done).Catch(done).Dispatch(ctx)
	if err != nil {
		return err
	}
	p.followBatch(ctx, e.Origin, e.ID, batch)

	return nil
}

func (e *queuedExport) writeRange(ctx context.Context, user auth.Authenticatable, index int) error {
	p, resource, ctx, err := resume(ctx, e.Origin, user, bind.BuiltinExport)
	if err != nil {
		return jobError(err)
	}

	return jobError(resource.writeExportRange(ctx, p, e, index))
}

func (e *queuedExport) finish(ctx context.Context, user auth.Authenticatable) error {
	if isTold, err := isToldRun(ctx, e.ID); err != nil || isTold {
		return err
	}
	p, resource, ctx, err := resume(ctx, e.Origin, user, bind.BuiltinExport)
	if err != nil {
		return jobError(err)
	}

	return jobError(resource.finishExport(ctx, p, e))
}

// The user hears of it whether the panel still admits them or not.
func (e *queuedExport) abandon(ctx context.Context, user auth.Authenticatable) error {
	if isTold, err := isToldRun(ctx, e.ID); err != nil || isTold {
		return err
	}
	p, resource, req, err := restore(ctx, e.Origin, user)
	if err != nil {
		return err
	}

	return failExport(req.Context(), p, resource, e)
}
