package halogen

import (
	"bufio"
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"iter"
	"net/http"
	"path"
	"reflect"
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
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/wire"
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

// ExportPlanTimeout is how long the plan of a queued export may read the
// list's keys for.
const ExportPlanTimeout = 30 * time.Minute

const exportChunk = 500

// A minute, for one user.
var exportLimit = rate.PerMinute(10)

type exportRequest struct {
	Query   string   `json:"query,omitzero"`
	Columns []string `json:"columns,omitzero"`
	Format  string   `json:"format,omitzero"`
	Keys    []string `json:"keys,omitzero"`
	Except  []string `json:"except,omitzero"`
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

// The policy is checked before anything else is read.
func (r *Resource[M, U]) storeExport(p *Panel[U], req *web.Request) *web.Response {
	if err := r.authorizeExport(req); err != nil {
		return web.Fail(err)
	}
	if r.export == nil {
		return web.Abort(http.StatusNotFound)
	}
	body, err := req.Bind[exportRequest]()
	if err != nil {
		return web.Fail(err)
	}
	at, listQuery := r.originAt(req, p), body.Query
	if at.Relation != "" {
		body.Query = namespacedQuery(body.Query, at.Relation)
	}
	if _, err := rate.Attempt(req, "halogen.exports:"+files.Owner(auth.ID(req)), exportLimit); err != nil {
		return web.Fail(err)
	}
	sheet, format, err := r.chooseExport(req, p, body)
	if err != nil {
		return web.Fail(err)
	}
	keys, err := r.exportKeys(req, body, r.export.MaxRows+1)
	if err != nil {
		return web.Fail(err)
	}
	if !r.export.Queued && format.IsStreamed() && len(keys) <= r.export.MaxRows {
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
	lock := cache.Lock(exportStartKey(at, body), exportStartLock)
	first, err := lock.Acquire(req)
	if err != nil {
		return web.Fail(err)
	}
	if first {
		run := queuedExport{ID: str.ULID(), Origin: at, Request: body, Columns: sheet.Names(), Extension: format.Extension()}
		if _, err := queue.Dispatch(req, exportPlan[U]{Export: run, User: auth.User[U](req)}); err != nil {
			_, released := lock.Release(req)
			return web.Fail(errors.Join(err, released))
		}
	}
	NewNotification(p.trans(req, "exports.queued.title", nil)).
		Body(p.trans(req, "exports.queued.body", nil)).
		Status(schema.StatusInfo).
		send(req)
	if at.Relation != "" {
		return web.Back()
	}

	return r.backToList(req, listQuery)
}

func (r *Resource[M, U]) backToList(ctx context.Context, query string) *web.Response {
	list, err := r.IndexURL(ctx)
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

func (r *Resource[M, U]) chooseExport(ctx context.Context, p *Panel[U], body exportRequest) (bind.Sheet, bind.ExportFormat, error) {
	format, ok := r.export.Format(body.Format)
	if !ok {
		return nil, nil, exportInvalid("format", p.trans(ctx, "exports.format.unknown", nil))
	}
	sheet, err := r.userSheet(ctx)
	if err != nil {
		return nil, nil, err
	}
	chosen, unknown, ok := sheet.Select(body.Columns)
	switch {
	case unknown != "":
		return nil, nil, exportInvalid("columns", p.trans(ctx, "exports.columns.unknown", map[string]string{"column": unknown}))
	case !ok:
		return nil, nil, exportInvalid("columns", p.trans(ctx, "exports.columns.required", nil))
	}

	return chosen, format, nil
}

func exportInvalid(field, message string) error {
	var invalid validation.Errors
	invalid.Add(field, message)

	return &web.InputError{Fields: invalid}
}

func (r *Resource[M, U]) userSheet(ctx context.Context) (bind.Sheet, error) {
	seen, err := r.tableFor(ctx)
	if err != nil {
		return nil, err
	}
	table, err := bind.AdjustTable(ctx, r.list.Adjustments, r.declared.Table)
	if err != nil {
		return nil, err
	}

	return r.export.Sheet(seen.withheld.Table(table).Columns, r.export.Labels(ctx), seen.hidden), nil
}

func (r *Resource[M, U]) exportKeys(ctx context.Context, body exportRequest, limit int) ([]any, error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return nil, err
	}
	list := table.list
	query := table.sorted(bind.ParseQuery(body.Query, list))
	filtered := r.aggregateQueries(ctx, list.Aggregates)
	scoped := r.trashScope(ctx, query)
	if body.Keys != nil {
		scoped = scoped.WhereIn(r.routeKey, body.Keys)
	}
	if len(body.Except) > 0 {
		scoped = scoped.WhereNotIn(r.routeKey, body.Except)
	}
	listing, err := bind.List(ctx, scoped, list, query, r.keyColumn, filtered)
	if err != nil {
		return nil, err
	}

	return listing.Keys(ctx, limit)
}

func (r *Resource[M, U]) exportRows(ctx context.Context, sheet bind.Sheet, keys []any) iter.Seq2[[]bind.ExportCell, error] {
	return func(yield func([]bind.ExportCell, error) bool) {
		table, err := r.tableFor(ctx)
		if err != nil {
			yield(nil, err)
			return
		}
		list := table.list
		names := sheet.Names()
		zone := i18n.Timezone(ctx)
		for chunk := range slices.Chunk(keys, exportChunk) {
			builder := r.scoped(ctx).WhereIn(r.keyColumn, chunk)
			if relations := slices.Compact(slices.Sorted(slices.Values(append(list.Relations(), r.export.Relations...)))); len(relations) > 0 {
				builder = builder.With(relations...)
			}
			aggregates := slices.Concat(list.Aggregates, r.export.Aggregates)
			filtered := r.aggregateQueries(ctx, aggregates)
			builder = bind.WithAggregates(builder, aggregates, filtered)
			records, err := builder.Get(ctx)
			if err != nil {
				yield(nil, err)
				return
			}
			if err := r.loadAggregates(ctx, records, aggregates, filtered); err != nil {
				yield(nil, err)
				return
			}
			writer := wire.NewNumberWriter()
			byKey := make(map[string]int, len(records))
			rows := make([]schema.ResourceRecord, len(records))
			for i := range records {
				key, err := writer.Attribute(&records[i], r.keyColumn)
				if err == nil {
					rows[i], err = exportRow(writer, list, r.export.Columns, &records[i], names)
				}
				if err != nil {
					yield(nil, err)
					return
				}
				byKey[keyOf(key)] = i
			}
			for _, key := range chunk {
				i, ok := byKey[fmt.Sprint(key)]
				if ok && !yield(sheet.Cells(&records[i], rows[i], zone), nil) {
					return
				}
			}
		}
	}
}

func exportRow(writer *wire.Writer, list *bind.Table, columns []bind.ExportColumn, record any, names []string) (schema.ResourceRecord, error) {
	row, err := writer.Attributes(record, names)
	if err != nil {
		return nil, err
	}
	if err := list.Row(writer, record, row); err != nil {
		return nil, err
	}
	for _, column := range columns {
		if column.Relation == "" || !slices.Contains(names, column.Name) {
			continue
		}
		if row[column.Name], err = writer.Related(record, column.Relation, column.Column); err != nil {
			return nil, err
		}
	}

	return row, nil
}

func keyOf(value jsontext.Value) string {
	var text string
	if json.Unmarshal(value, &text) == nil {
		return text
	}

	return string(value)
}

func (r *Resource[M, U]) streamExport(p *Panel[U], req *web.Request) *web.Response {
	if !req.HasValidSignature() {
		return web.Abort(http.StatusForbidden)
	}
	if r.export == nil {
		return web.Abort(http.StatusNotFound)
	}
	key := exportStreamKey(req.PathValue("token"))
	pending, ok, err := cache.Get[pendingStream](req, key)
	switch {
	case err != nil:
		return web.Fail(err)
	case !ok || pending.Origin.withoutLocale() != r.originAt(req, p).withoutLocale():
		return web.Abort(http.StatusNotFound)
	}
	if err := claimOnce(req, key, exportStreamLifetime); err != nil {
		return web.Fail(err)
	}
	if err := r.authorizeExport(req); err != nil {
		return web.Fail(err)
	}
	sheet, format, err := r.chooseExport(req, p, pending.Request)
	if err != nil {
		return web.Fail(err)
	}
	keys, err := r.exportKeys(req, pending.Request, r.export.MaxRows)
	if err != nil {
		return web.Fail(err)
	}
	headers, protected := sheet.Headers()
	dispatch(req, ExportDownloaded{Panel: p.path, Resource: r.labels.Slug, Actor: auth.ID(req)})

	return web.StreamDownload(pending.Origin.fileName(r.labels.Slug)+"."+format.Extension(), func(w io.Writer) error {
		ctx, cancel := context.WithTimeout(req, r.export.Timeout)
		defer cancel()
		return format.Write(w, headers, protected, r.exportRows(ctx, sheet, keys))
	}).WithHeader("Content-Type", format.ContentType())
}

func (r *Resource[M, U]) downloadExport(p *Panel[U], req *web.Request) *web.Response {
	if r.export == nil {
		return web.Abort(http.StatusNotFound)
	}
	name := req.PathValue("file")
	id, extension, ok := strings.Cut(name, ".")
	format := slices.IndexFunc(r.export.Formats, func(format bind.ExportFormat) bool { return format.Extension() == extension })
	if !ok || len(id) != 26 || !isAlphanumeric(id) || format < 0 {
		return web.Abort(http.StatusNotFound)
	}
	if err := r.authorizeExport(req); err != nil {
		return web.Fail(err)
	}
	if expired := p.expired(req, id); expired != nil {
		return expired
	}
	at := r.originAt(req, p)
	disk, path := r.exportFiles(p).Use(req), at.directory()+"/"+name
	exists, err := disk.Exists(req, path)
	if err != nil {
		return web.Fail(err)
	}
	if !exists {
		return web.Abort(http.StatusNotFound)
	}
	dispatch(req, ExportDownloaded{Panel: p.path, Resource: r.labels.Slug, Actor: auth.ID(req), File: name})

	return web.DiskDownload(disk, path, at.fileName(r.labels.Slug)+"."+extension).WithHeader("Content-Type", r.export.Formats[format].ContentType())
}

// ExportsRetention keeps the files of queued exports and imports, the
// downloads that their notifications link to and the rows that an import
// failed on, for retention rather than a week, as in
// ExportsRetention(30 * 24 * time.Hour). A download of an older file
// answers that it expired, even before Prune deletes it. A retention that
// isn't positive fails the panel's boot.
func (p *Panel[U]) ExportsRetention(retention time.Duration) *Panel[U] {
	p.checks.sets("ExportsRetention")
	if retention <= 0 {
		p.checks.problem(fmt.Errorf("the exports' retention %s isn't positive", retention))
	}
	p.exportsRetention = retention

	return p
}

func (p *Panel[U]) retention() time.Duration {
	if p.exportsRetention == 0 {
		return defaultExportsRetention
	}

	return p.exportsRetention
}

// Inertia's error page shows a 410 by its reason alone, so the panel renders its own.
func (p *Panel[U]) expired(ctx context.Context, id string) *web.Response {
	written, err := ulid.Parse(id)
	if err != nil || date.Now(ctx).Sub(written.Timestamp()) <= p.retention() {
		return nil
	}
	days := (p.retention() + 24*time.Hour - 1) / (24 * time.Hour)
	message := p.trans(ctx, "exports.expired", map[string]string{"days": strconv.FormatInt(int64(days), 10)})

	return inertia.RenderPage(pages.Error{Error: schema.PageError{Status: http.StatusGone, Message: message}}).
		WithStatus(http.StatusGone)
}

// Prune deletes the panel's stale files and returns how many it deleted:
// the uploads that no save took within their day, and the files of queued
// exports and imports last written more than its ExportsRetention ago, on
// the panel's files disk and each disk that an export's or an import's
// FileDisk names, with the record of the rows of its imports that started
// as long ago. It deletes the discussions' messages of the records that no
// longer exist, and the collaborative drafts left idle past their
// retention, too. The panel runs it every hour on the application's
// schedule, and halogen:prune at once.
func (p *Panel[U]) Prune(ctx context.Context) (int, error) {
	deleted, err := files.Prune(ctx, p.files())
	if err != nil {
		return deleted, err
	}
	disks := []string{p.filesDisk}
	for _, resource := range p.resources {
		for _, disk := range resource.transferDisks() {
			if !slices.Contains(disks, disk[1]) {
				disks = append(disks, disk[1])
			}
		}
	}
	storages := make([]files.Storage, len(disks))
	directories := make([][]string, len(disks))
	var imports []string
	for i, disk := range disks {
		storages[i] = files.Storage{Disk: disk}
		if directories[i], err = p.transferDirectories(ctx, storages[i]); err != nil {
			return deleted, err
		}
		found, err := importsIn(ctx, storages[i], directories[i])
		if err != nil {
			return deleted, err
		}
		imports = append(imports, found...)
	}
	// The receipts go first: the work files are how the panel tells its own
	// imports from another panel's.
	if err := p.pruneImportedRows(ctx, imports); err != nil {
		return deleted, err
	}
	for i, storage := range storages {
		for _, directory := range directories[i] {
			pruned, err := files.PruneOlder(ctx, storage, directory, p.retention())
			deleted += pruned
			if err != nil {
				return deleted, err
			}
		}
	}

	if err := p.pruneDiscussions(ctx); err != nil {
		return deleted, err
	}
	if err := p.pruneDrafts(ctx); err != nil {
		return deleted, err
	}

	return deleted, p.pruneActivity(ctx)
}

// Panels may share the disk, so each reads only its own directories.
func (p *Panel[U]) transferDirectories(ctx context.Context, storage files.Storage) ([]string, error) {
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

func (p *Panel[U]) schedulePrune(app *laravel.Registrar) {
	app.Schedule(func(_ context.Context, s *schedule.Schedule) {
		s.Call("halogen:"+p.id+":prune", func(ctx context.Context) error {
			_, err := p.Prune(ctx)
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

func (r *Resource[M, U]) exportFiles(p *Panel[U]) files.Storage {
	if r.export != nil && r.export.Disk != "" {
		return files.Storage{Disk: r.export.Disk}
	}

	return p.files()
}

func (r *Resource[M, U]) planExport(ctx context.Context, p *Panel[U], export *queuedExport) error {
	if err := r.authorizeExport(ctx); err != nil {
		return err
	}
	if _, err := r.frozenSheet(ctx, export); err != nil {
		return err
	}
	ctx, cancel := context.WithTimeout(ctx, ExportPlanTimeout)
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

func (r *Resource[M, U]) writeExportRange(ctx context.Context, p *Panel[U], export *queuedExport, index int) error {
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
	var part bytes.Buffer
	for cells, err := range r.exportRows(ctx, sheet, plain) {
		if err != nil {
			return err
		}
		encoded, err := json.Marshal(cells)
		if err != nil {
			return err
		}
		part.Write(encoded)
		part.WriteByte('\n')
	}

	return disk.Put(ctx, fmt.Sprintf("%s/%06d.part", export.work(), index), part.Bytes())
}

// A 403 once the user lost a column, since the file would mix two sets of columns under one header.
func (r *Resource[M, U]) frozenSheet(ctx context.Context, export *queuedExport) (bind.Sheet, error) {
	sheet, err := r.userSheet(ctx)
	if err != nil {
		return nil, err
	}
	chosen, ok := sheet.Frozen(export.Columns)
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "the columns that the user may see changed during the export")
	}

	return chosen, nil
}

// The parts go last, so a retry after the notification only deletes them.
func (r *Resource[M, U]) finishExport(ctx context.Context, p *Panel[U], export *queuedExport) error {
	if err := r.authorizeExport(ctx); err != nil {
		return err
	}
	sheet, err := r.frozenSheet(ctx, export)
	if err != nil {
		return err
	}
	at := slices.IndexFunc(r.export.Formats, func(format bind.ExportFormat) bool { return format.Extension() == export.Extension })
	if at < 0 {
		return web.Errorf(http.StatusNotFound, "the export no longer offers its format, %s", export.Extension)
	}
	format := r.export.Formats[at]
	disk := r.exportFiles(p).Use(ctx)
	notified := export.work() + "/notified"
	done, err := disk.Exists(ctx, notified)
	switch {
	case err != nil:
		return err
	case done:
		return disk.DeleteDirectory(ctx, export.work())
	}
	rows := func(yield func([]bind.ExportCell, error) bool) {
		for i := range export.Ranges {
			part, err := disk.Get(ctx, fmt.Sprintf("%s/%06d.part", export.work(), i))
			if err != nil {
				yield(nil, err)
				return
			}
			lines := bufio.NewScanner(bytes.NewReader(part))
			lines.Buffer(nil, 64<<20)
			for lines.Scan() {
				var cells []bind.ExportCell
				if err := json.Unmarshal(lines.Bytes(), &cells); err != nil {
					yield(nil, err)
					return
				}
				if !yield(cells, nil) {
					return
				}
			}
		}
	}
	headers, protected := sheet.Headers()
	var file bytes.Buffer
	if err := format.Write(&file, headers, protected, rows); err != nil {
		return err
	}
	if err := disk.Put(ctx, export.file(), file.Bytes()); err != nil {
		return err
	}
	link, err := urls.Route(ctx, p.transferRoute(export.Origin, exportsRoute+".show"), export.Origin.routeParams("exports", "exports", "file", export.ID+"."+export.Extension)...)
	if err != nil {
		return err
	}
	notification := NewNotification(p.trans(ctx, "exports.completed.title", nil)).
		Body(p.transChoice(ctx, "exports.completed.body", export.Rows)).
		Status(schema.StatusSuccess).
		Actions(NewNotificationAction(p.trans(ctx, "exports.completed.download", nil)).URL(link).OpenURLInNewTab().MarkAsRead())
	if err := p.notifyQueued(ctx, notification); err != nil {
		return err
	}
	if err := disk.Put(ctx, notified, nil); err != nil {
		return err
	}

	return disk.DeleteDirectory(ctx, export.work())
}

func failExport[U auth.Authenticatable](ctx context.Context, p *Panel[U], resource transfers[U], export *queuedExport) error {
	disk := resource.exportFiles(p).Use(ctx)
	if err := disk.DeleteDirectory(ctx, export.work()); err != nil {
		return err
	}
	if err := disk.Delete(ctx, export.file()); err != nil {
		return err
	}
	notification := NewNotification(p.trans(ctx, "exports.failed.title", nil)).
		Body(p.trans(ctx, "exports.failed.body", nil)).
		Status(schema.StatusDanger)

	return p.notifyQueued(ctx, notification)
}

func (p *Panel[U]) notifyQueued(ctx context.Context, notification *Notification) error {
	user := auth.User[U](ctx)
	if user == nil {
		return auth.DenyAsNotFound()
	}

	return notification.SendToDatabase(ctx, *user)
}

type exportPlan[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportPlan[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the job for the panel's user type.
func (exportPlan[U]) JobName() string { return "halogen.exports.plan:" + userTypeName[U]() }

// JobOptions gives the plan its timeout.
func (exportPlan[U]) JobOptions() queue.Options { return queue.Options{Timeout: ExportPlanTimeout} }

// Handle plans the export and queues its batch.
func (j exportPlan[U]) Handle(ctx context.Context) error {
	p, resource, ctx, err := resume(ctx, j.Export.Origin, j.User)
	if err != nil {
		return jobError(err)
	}
	if err := resource.planExport(ctx, p, &j.Export); err != nil {
		return jobError(err)
	}
	jobs := make([]any, j.Export.Ranges)
	for i := range jobs {
		jobs[i] = exportRange[U]{Export: j.Export, Range: i, User: j.User}
	}
	done := exportDone[U](j)
	_, err = queue.NewBatch(jobs...).Name("halogen.export." + j.Export.Origin.Resource).Then(done).Catch(done).Dispatch(ctx)

	return err
}

// Failed deletes the frozen ranges and tells the user that the export
// failed, whether the panel still admits them or not.
func (j exportPlan[U]) Failed(ctx context.Context, _ error) error {
	p, resource, req, err := restore(ctx, j.Export.Origin, j.User)
	if err != nil {
		return err
	}

	return failExport(req.Context(), p, resource, &j.Export)
}

type exportRange[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	Range  int          `json:"range"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportRange[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the job for the panel's user type.
func (exportRange[U]) JobName() string { return "halogen.exports.range:" + userTypeName[U]() }

// Handle writes the range's part of the file.
func (j exportRange[U]) Handle(ctx context.Context) error {
	p, resource, ctx, err := resume(ctx, j.Export.Origin, j.User)
	if err != nil {
		return jobError(err)
	}

	return jobError(resource.writeExportRange(ctx, p, &j.Export, j.Range))
}

// A callback runs once and its error is only logged, so it queues exportFinish, which the queue retries.
type exportDone[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportDone[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the callback for the panel's user type.
func (exportDone[U]) JobName() string { return "halogen.exports.done:" + userTypeName[U]() }

// Then queues the job that writes the file and sends its link.
func (j exportDone[U]) Then(ctx context.Context) error {
	_, err := queue.Dispatch(ctx, exportFinish[U]{Export: j.Export, User: j.User})

	return err
}

// Catch queues the job that deletes what the export wrote and tells the
// user that it failed.
func (j exportDone[U]) Catch(ctx context.Context, _ error) error {
	_, err := queue.Dispatch(ctx, exportFinish[U]{Export: j.Export, Abandoned: true, User: j.User})

	return err
}

type exportFinish[U auth.Authenticatable] struct {
	Export queuedExport `json:"export"`
	// Abandoned says that the batch failed.
	Abandoned bool `json:"abandoned,omitzero"`
	User      *U   `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job exports.
func (j exportFinish[U]) Resource() string { return j.Export.Origin.Resource }

// JobName names the job for the panel's user type.
func (exportFinish[U]) JobName() string { return "halogen.exports.finish:" + userTypeName[U]() }

// JobOptions retries the job, and gives it the plan's timeout, since it
// writes the whole file.
func (exportFinish[U]) JobOptions() queue.Options {
	return queue.Options{Tries: finishTries, Backoff: []time.Duration{finishBackoff}, Timeout: ExportPlanTimeout}
}

// Handle writes the file and sends its link, or deletes what a failed
// export wrote and tells the user.
func (j exportFinish[U]) Handle(ctx context.Context) error {
	if j.Abandoned {
		p, resource, req, err := restore(ctx, j.Export.Origin, j.User)
		if err != nil {
			return jobError(err)
		}
		return failExport(req.Context(), p, resource, &j.Export)
	}
	p, resource, ctx, err := resume(ctx, j.Export.Origin, j.User)
	if err != nil {
		return jobError(err)
	}

	return jobError(resource.finishExport(ctx, p, &j.Export))
}

// Failed deletes what the export wrote and tells the user that it failed,
// whether the panel still admits them or not, once the file can't be
// written.
func (j exportFinish[U]) Failed(ctx context.Context, _ error) error {
	if j.Abandoned {
		return nil
	}

	return exportFinish[U]{Export: j.Export, Abandoned: true, User: j.User}.Handle(ctx)
}

// Panels of different user types need jobs of their own.
func userTypeName[U any]() string {
	return reflect.TypeFor[U]().String()
}
