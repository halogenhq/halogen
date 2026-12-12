package halogen

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/queue"
	"go.laravel.com/rate"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// importLimit is how many imports a user starts a minute.
var importLimit = rate.PerMinute(5)

// importBody is the body of POST {resource}/imports: the file, and the
// header of the file's column that each column of the import reads, null
// for none, by column.
type importBody struct {
	File    *web.Upload        `json:"file"`
	Mapping map[string]*string `json:"mapping"`
}

// queuedImport is an import that a queue writes, in chunks of its rows.
type queuedImport struct {
	ID        string         `json:"id"`
	Origin    origin         `json:"origin"`
	Header    []string       `json:"header"`
	Positions map[string]int `json:"positions"`
	Rows      int            `json:"rows"`
	Chunks    int            `json:"chunks"`
}

// importLine is a row of an import's file, with its line in the file.
type importLine struct {
	Line  int      `json:"line"`
	Cells []string `json:"cells"`
}

// importResult is what a chunk of an import wrote: how many rows, and the
// rows that failed, each with why.
type importResult struct {
	Written  int             `json:"written"`
	Failures []importFailure `json:"failures"`
}

type importFailure struct {
	Line   int      `json:"line"`
	Cells  []string `json:"cells"`
	Reason string   `json:"reason"`
}

func (i *queuedImport) work() string {
	return i.Origin.directory() + "/imports/" + i.ID
}

// importFailuresFile is the path of the failed rows' file of the import id
// that started at at.
func importFailuresFile(at origin, id string) string {
	return at.directory() + "/" + id + "-failures.csv"
}

// importExample answers GET {resource}/imports/example with a CSV file of
// the import's columns' labels and examples, each kept from running as a
// formula.
func (r *Resource[M, U]) importExample(p *Panel[U], req *web.Request) *web.Response {
	if r.imports == nil {
		return web.Abort(http.StatusNotFound)
	}
	if err := r.authorizeImport(req); err != nil {
		return web.Fail(err)
	}
	labels, examples := make([]string, len(r.imports.Columns)), make([]string, len(r.imports.Columns))
	protected := make([]bool, len(r.imports.Columns))
	for i, column := range r.imports.Columns {
		labels[i], protected[i] = column.Label, true
		if column.Example != nil {
			examples[i] = *column.Example
		}
	}
	file := "\ufeff" + r.imports.Line(labels, protected) + r.imports.Line(examples, protected)

	return web.Attachment(r.originAt(req, p).fileName(r.labels.Slug)+"-example.csv", strings.NewReader(file)).WithHeader("Content-Type", "text/csv; charset=utf-8")
}

// storeImport answers POST {resource}/imports: it reads the file, maps its
// columns, and queues a batch of a job per chunk of its rows, then goes back
// with a toast. A user whom the policy doesn't let import gets a 403, and
// starts five imports a minute; a file that the import can't read, or a
// mapping without a required column, is a 422.
func (r *Resource[M, U]) storeImport(p *Panel[U], req *web.Request) *web.Response {
	if r.imports == nil {
		return web.Abort(http.StatusNotFound)
	}
	if err := r.authorizeImport(req); err != nil {
		return web.Fail(err)
	}
	if _, err := rate.Attempt(req, "halogen.imports:"+files.Owner(auth.ID(req)), importLimit); err != nil {
		return web.Fail(err)
	}
	body, err := req.Bind[importBody]()
	if err != nil {
		return web.Fail(err)
	}
	rows, err := r.readImport(req, p, body.File)
	if err != nil {
		return web.Fail(err)
	}
	positions, missing := r.imports.Map(rows[0], body.Mapping)
	if len(missing) > 0 {
		return web.Fail(unmapped(req, p, missing))
	}
	slug := r.labels.Slug
	run := queuedImport{ID: str.ULID(), Origin: r.originAt(req, p), Header: rows[0], Positions: positions, Rows: len(rows) - 1}
	disk := r.importFiles(p).Use(req)
	var jobs []any
	for chunk := range slices.Chunk(rows[1:], r.imports.ChunkSize) {
		lines := make([]importLine, len(chunk))
		for i, cells := range chunk {
			lines[i] = importLine{Line: run.Chunks*r.imports.ChunkSize + i + 2 + r.imports.HeaderOffset, Cells: cells}
		}
		encoded, err := json.Marshal(lines)
		if err != nil {
			return web.Fail(err)
		}
		if err := disk.Put(req, fmt.Sprintf("%s/%06d.json", run.work(), run.Chunks), encoded); err != nil {
			return web.Fail(err)
		}
		jobs = append(jobs, importChunk[U]{Import: run, Chunk: run.Chunks, User: auth.User[U](req)})
		run.Chunks++
	}
	done := importDone[U]{Import: run, User: auth.User[U](req)}
	if _, err := queue.NewBatch(jobs...).Name("halogen.import." + slug).Then(done).Catch(done).Dispatch(req); err != nil {
		return web.Fail(err)
	}
	dispatch(req, ImportStarted{Panel: p.path, Resource: slug, Actor: auth.ID(req), Rows: run.Rows})
	NewNotification(p.trans(req, "imports.queued.title", nil)).
		Body(p.transChoice(req, "imports.queued.body", run.Rows)).
		Status(StatusInfo).
		send(req)

	return web.Back()
}

// unmapped returns the 422 of a mapping that leaves the required columns
// missing without a column of the file.
func unmapped[U auth.Authenticatable](ctx context.Context, p *Panel[U], missing []bind.ImportColumn) error {
	var invalid validation.Errors
	for _, column := range missing {
		invalid.Add("mapping."+column.Name, p.trans(ctx, "imports.mapping.required", map[string]string{"column": column.Label}))
	}

	return &web.InputError{Fields: invalid}
}

// ImportRow writes one row of the import of the resource whose slug is
// resource, in the panel whose ID is panel and under the tenant whose route
// key is tenant, "" in a panel without tenants, as user, as a job of the
// import's batch writes it, with no file, queue or notification: headers
// are the file's headers, cells the row's, and mapping the header of the
// file's column that each of the import's columns reads, by column, the
// import guessing those that it leaves out. It reports whether it wrote the
// row, and else why not, as the file of failed rows says it. It fails as
// the import's request does: with a 404 for a resource without an import, a
// 403 for a user whom the panel or the policy refuses, a 422 for a row
// without a column that the import requires, and on a server's error of
// the write. halogentest.ImportRow runs it in a test.
func ImportRow[U auth.Authenticatable](ctx context.Context, panel, tenant, resource string, user *U, headers, cells []string, mapping map[string]string) (bool, string, error) {
	at := origin{Panel: panel, Tenant: tenant, Resource: resource}
	p, moves, ctx, err := resume(ctx, at, user)
	if err != nil {
		return false, "", err
	}
	at.Owner = auth.ID(ctx)
	if tenant, ok := tenantOf(ctx); ok {
		at.TenantKey = fmt.Sprint(tenant.key)
	}
	chosen := make(map[string]*string, len(mapping))
	for column, header := range mapping {
		chosen[column] = &header
	}

	return moves.importOne(ctx, p, at, headers, cells, chosen)
}

// importOne writes cells, a row of a file whose header is headers, as a job
// of the import writes it, once the user on ctx may import: with the file's
// columns that mapping and the import's guesses choose.
func (r *Resource[M, U]) importOne(ctx context.Context, p *Panel[U], at origin, headers, cells []string, mapping map[string]*string) (bool, string, error) {
	if r.imports == nil {
		return false, "", web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := r.authorizeImport(ctx); err != nil {
		return false, "", err
	}
	positions, missing := r.imports.Map(headers, mapping)
	if len(missing) > 0 {
		return false, "", unmapped(ctx, p, missing)
	}

	return r.importRow(ctx, p, &queuedImport{Origin: at, Header: headers, Positions: positions}, cells)
}

// readImport returns the rows of upload, the header's first, or the 422
// that says why the import refuses it.
func (r *Resource[M, U]) readImport(ctx context.Context, p *Panel[U], upload *web.Upload) ([][]string, error) {
	refuse := func(message string) error {
		var invalid validation.Errors
		invalid.Add("file", message)
		return &web.InputError{Fields: invalid}
	}
	if upload == nil {
		return nil, refuse(p.trans(ctx, "imports.file.unreadable", nil))
	}
	file, err := upload.Open()
	if err != nil {
		return nil, err
	}
	data, err := io.ReadAll(io.LimitReader(file, r.imports.MaxBytes+1))
	if closeErr := file.Close(); err == nil {
		err = closeErr
	}
	if err != nil {
		return nil, err
	}
	rows, err := r.imports.Read(data)
	refused, ok := errors.AsType[*bind.ImportRefusal](err)
	switch {
	case ok:
		replace := map[string]string{"row": strconv.Itoa(refused.Row)}
		switch refused.Reason {
		case "too_large":
			replace["max"] = strconv.FormatInt(max(r.imports.MaxBytes>>20, 1), 10)
		case "too_large_unpacked":
			replace["max"] = strconv.FormatInt(max(r.imports.MaxUnpackedBytes>>20, 1), 10)
		case "too_many_rows":
			replace["max"] = strconv.Itoa(r.imports.MaxRows)
		case "too_many_columns":
			replace["max"] = "200"
		}
		return nil, refuse(p.trans(ctx, "imports.file."+refused.Reason, replace))
	case err != nil:
		return nil, err
	}

	return rows, nil
}

// importFiles returns where the import keeps its files: its own disk, or
// the panel's files disk.
func (r *Resource[M, U]) importFiles(p *Panel[U]) files.Storage {
	if r.imports != nil && r.imports.Disk != "" {
		return files.Storage{Disk: r.imports.Disk}
	}

	return p.files()
}

// importChunk writes the rows of an import's chunk, each through the
// resource's form, and records how many it wrote and those that failed.
func (r *Resource[M, U]) importChunk(ctx context.Context, p *Panel[U], run *queuedImport, chunk int) error {
	if err := r.authorizeImport(ctx); err != nil {
		return err
	}
	disk := r.importFiles(p).Use(ctx)
	path := fmt.Sprintf("%s/%06d", run.work(), chunk)
	stored, err := disk.Get(ctx, path+".json")
	if err != nil {
		return err
	}
	var lines []importLine
	if err := json.Unmarshal(stored, &lines); err != nil {
		return err
	}
	var result importResult
	for _, line := range lines {
		written, reason, err := r.importRow(ctx, p, run, line.Cells)
		switch {
		case err != nil:
			return err
		case written:
			result.Written++
		default:
			result.Failures = append(result.Failures, importFailure{Line: line.Line, Cells: line.Cells, Reason: reason})
		}
	}
	encoded, err := json.Marshal(result)
	if err != nil {
		return err
	}

	return disk.Put(ctx, path+".result", encoded)
}

// importRow writes cells, a row of the file: it updates the record that the
// import's ResolveRecord column finds in the resource's scope, or creates
// one, as writeImported does. It returns false with the reason that a row
// failed, or an error that isn't the row's.
func (r *Resource[M, U]) importRow(ctx context.Context, p *Panel[U], run *queuedImport, cells []string) (bool, string, error) {
	input := map[string]jsontext.Value{}
	for _, column := range r.imports.Columns {
		at, ok := run.Positions[column.Name]
		if !ok || at >= len(cells) {
			continue
		}
		value, writes := column.Value(cells[at])
		if !writes {
			continue
		}
		if column.Related != nil && value.Kind() == '"' {
			key, found, err := r.relatedKey(ctx, column, value)
			if err != nil {
				return false, "", err
			}
			if !found {
				return false, p.trans(ctx, "imports.row.no_match", map[string]string{"column": run.Header[at], "value": cells[at]}), nil
			}
			value = key
		}
		input[column.Name] = value
	}
	resolve := r.imports.Resolve
	if resolve == "" || len(input[resolve]) == 0 || input[resolve].Kind() == 'n' {
		return r.writeImported(ctx, p, input, nil)
	}
	value, err := r.writtenValue(ctx, resolve, input[resolve])
	if err != nil {
		// A value that the field can't take matches no record, and the
		// create's validation says why.
		value = nil
	}
	// Rows of chunks that run at once, and of imports that overlap, find
	// and create their record one at a time, so that two rows of one record
	// create it once.
	identity := sha256.Sum256(fmt.Appendf(nil, "%s\x00%s\x00%s\x00%s\x00%s\x00%s\x00%v", run.Origin.Panel, run.Origin.TenantKey, run.Origin.Resource, run.Origin.Record, run.Origin.Relation, resolve, value))
	var written bool
	var reason string
	locked := cache.Lock("halogen.imports.record:"+hex.EncodeToString(identity[:]), importRowLock).BlockRun(ctx, importRowLock, func(ctx context.Context) error {
		found, err := r.scoped(ctx).Where(resolve, "=", value).Limit(1).Get(ctx)
		if err != nil {
			return err
		}
		var record *M
		if len(found) > 0 {
			record = &found[0]
		}
		written, reason, err = r.writeImported(ctx, p, input, record)
		return err
	})
	if _, timedOut := errors.AsType[*cache.LockTimeoutError](locked); timedOut {
		return false, "", fmt.Errorf("halogen: another row of the import's record held it for %s", importRowLock)
	}

	return written, reason, locked
}

// importRowLock is how long a row of an import waits for another row of
// the same record, and holds it at most.
const importRowLock = time.Minute

// writeImported writes input, a row of the import: it updates record, with
// the file's columns alone, or creates one with the import's FillOnCreate
// values when record is nil, as the resource's form does, with its policy,
// validation, hooks and events.
func (r *Resource[M, U]) writeImported(ctx context.Context, p *Panel[U], input map[string]jsontext.Value, record *M) (bool, string, error) {
	if record == nil && r.imports.UpdateOnly {
		return false, p.trans(ctx, "imports.row.no_record", nil), nil
	}
	if record == nil {
		for column, value := range r.imports.Fill {
			encoded, err := json.Marshal(value)
			if err != nil {
				return false, "", err
			}
			input[column] = encoded
		}
	}
	body, err := json.Marshal(input)
	if err != nil {
		return false, "", err
	}
	write := func(ctx context.Context) error {
		ctx = context.WithValue(ctx, importedKey{}, slices.Collect(maps.Keys(input)))
		method := http.MethodPost
		if record != nil {
			method = http.MethodPatch
			// The update writes the file's columns alone, and the record
			// keeps the rest.
			ctx = context.WithValue(ctx, sectionKey{}, true)
		}
		request, err := http.NewRequestWithContext(ctx, method, "/", bytes.NewReader(body))
		if err != nil {
			return err
		}
		request.Header.Set("Content-Type", "application/json")
		request.Header.Set("Accept", "application/json")
		req := builtRequest(request)
		if record == nil {
			if err := r.AuthorizeCreate(req); err != nil {
				return err
			}
			_, err := r.Store(req)
			return err
		}
		if err := r.Authorize(req, schema.RecordAbilityUpdate, record); err != nil {
			return err
		}
		return r.Update(req, record)
	}
	if r.databaseTransactions(p.databaseTransactions) {
		err = inWriteTransaction(ctx, write)
	} else {
		err = write(ctx)
	}
	if err == nil {
		return true, "", nil
	}
	if reason, ok := r.rowReason(ctx, p, err); ok {
		return false, reason, nil
	}

	return false, "", err
}

// writtenValue returns the value that the form's field of column writes
// of value, as its record holds it, such as an address lowercased, which
// the import finds its record by.
func (r *Resource[M, U]) writtenValue(ctx context.Context, column string, value jsontext.Value) (any, error) {
	field, ok := r.input(column, OperationCreate)
	var state any
	if err := json.Unmarshal(value, &state); err != nil || !ok {
		return state, err
	}
	if field.Clean != nil {
		state = field.Clean(ctx, state)
	}
	cleaned, err := json.Marshal(state)
	if err != nil {
		return nil, err
	}
	wire := reflect.New(field.WireType()).Elem()
	if err := json.Unmarshal(cleaned, wire.Addr().Interface()); err != nil {
		return nil, err
	}
	written := reflect.New(field.Field.Type).Elem()
	if field.Dehydrate == nil {
		written.Set(wire)
	} else if err := field.Dehydrate(wire, written); err != nil {
		return nil, err
	}
	for written.Kind() == reflect.Pointer && !written.IsNil() {
		written = written.Elem()
	}

	return written.Interface(), nil
}

// importedKey is the context key of a row of an import, which holds the
// columns that the row writes.
type importedKey struct{}

// imported returns fields as the request on ctx writes them: a row of an
// import writes its columns even when the page shows their fields disabled
// or read-only, as a column that only an import sets.
func imported(ctx context.Context, fields []bind.Input) []bind.Input {
	columns, ok := ctx.Value(importedKey{}).([]string)
	if !ok {
		return fields
	}
	fields = slices.Clone(fields)
	for i, field := range fields {
		if slices.Contains(columns, field.Field.Column) {
			fields[i].Unwritten = slices.Clone(field.HiddenOn)
		}
	}

	return fields
}

// relatedKey returns, as JSON, the key of the record of column's related
// model whose title is value, or the fallback's when none is: among the
// records that the related model's resource in the panel lets the user
// reach, or else, in a panel without that resource, among the model's.
func (r *Resource[M, U]) relatedKey(ctx context.Context, column bind.ImportColumn, value jsontext.Value) (jsontext.Value, bool, error) {
	var title string
	if err := json.Unmarshal(value, &title); err != nil {
		return nil, false, err
	}
	titles := []string{title}
	if column.Fallback != nil {
		titles = append(titles, *column.Fallback)
	}
	related := column.Related
	var scoped scopedResource
	if panel, ok := ctx.Value(panelKey{}).(requestPanel); ok {
		scoped, _ = panel.resourceOf(related.Model)
	}
	for _, title := range titles {
		var keys []any
		var err error
		if scoped != nil {
			keys, err = scoped.keysByTitle(ctx, related.Title, related.Key, title)
		} else {
			keys, err = db.Table(related.Table).Where(related.Title, "=", title).Limit(1).Pluck[any](ctx, related.Key)
		}
		if err != nil {
			return nil, false, err
		}
		if len(keys) > 0 {
			key := keys[0]
			if text, ok := key.([]byte); ok {
				key = string(text)
			}
			encoded, err := json.Marshal(key)
			return encoded, err == nil, err
		}
	}

	return nil, false, nil
}

// keysByTitle returns the key column's value of the first record in the
// resource's scope for the user on ctx whose title column holds title.
func (r *Resource[M, U]) keysByTitle(ctx context.Context, title, key, value string) ([]any, error) {
	return r.scoped(ctx).Where(title, "=", value).Limit(1).Pluck[any](ctx, key)
}

// rowReason returns why a row failed, as the file of the failed rows says
// it: the messages of its invalid fields, that its record no longer exists
// or that the user may not write it, or a client error's message. It
// reports false for a server's error.
func (r *Resource[M, U]) rowReason(ctx context.Context, p *Panel[U], err error) (string, bool) {
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		var messages []string
		for _, field := range invalid.Fields {
			messages = append(messages, field.Messages...)
		}
		return strings.Join(messages, " "), true
	}
	status := web.StatusOf(err)
	denial, denied := errors.AsType[*auth.Denial](err)
	switch {
	case status == http.StatusNotFound:
		return p.trans(ctx, "imports.row.not_found", nil), true
	case denied:
		if message, ok := denialMessage(denial); ok {
			return message, true
		}
		return p.trans(ctx, "imports.row.forbidden", nil), true
	case status >= 400 && status < 500:
		return err.Error(), true
	}

	return p.trans(ctx, "imports.row.failed", nil), false
}

// finishImport writes the file of the rows that failed, if any, tells the
// user who started the import what it wrote, then deletes the chunks. A
// retry after the notification only deletes them.
func (r *Resource[M, U]) finishImport(ctx context.Context, p *Panel[U], run *queuedImport) error {
	disk := r.importFiles(p).Use(ctx)
	notified := run.work() + "/notified"
	done, err := disk.Exists(ctx, notified)
	switch {
	case err != nil:
		return err
	case done:
		return disk.DeleteDirectory(ctx, run.work())
	}
	written := 0
	var failures []importFailure
	for chunk := range run.Chunks {
		stored, err := disk.Get(ctx, fmt.Sprintf("%s/%06d.result", run.work(), chunk))
		if err != nil {
			continue
		}
		var result importResult
		if err := json.Unmarshal(stored, &result); err != nil {
			return err
		}
		written += result.Written
		failures = append(failures, result.Failures...)
	}
	notification := NewNotification(p.trans(ctx, "imports.completed.title", nil)).Status(StatusSuccess)
	body := p.transChoice(ctx, "imports.completed.body", written)
	if failed := run.Rows - written; failed > 0 {
		if err := disk.Put(ctx, importFailuresFile(run.Origin, run.ID), r.failuresCSV(ctx, p, run, failures)); err != nil {
			return err
		}
		link, err := urls.Route(ctx, p.transferRoute(run.Origin, importsRoute+".failures"), run.Origin.routeParams(ctx, "import", run.ID)...)
		if err != nil {
			return err
		}
		body += " " + p.transChoice(ctx, "imports.completed.failed", failed)
		notification.Status(StatusWarning).Actions(NewNotificationAction(p.trans(ctx, "imports.completed.download_failures", nil)).URL(link).OpenURLInNewTab().MarkAsRead())
	}
	if err := p.notifyQueued(ctx, notification.Body(body)); err != nil {
		return err
	}
	if err := disk.Put(ctx, notified, nil); err != nil {
		return err
	}

	return disk.DeleteDirectory(ctx, run.work())
}

// failuresCSV returns the file of the rows that failed: the file's columns
// and why each row failed, with a sensitive column's cells left blank.
func (r *Resource[M, U]) failuresCSV(ctx context.Context, p *Panel[U], run *queuedImport, failures []importFailure) []byte {
	sensitive := map[int]bool{}
	for _, column := range r.imports.Columns {
		if at, ok := run.Positions[column.Name]; ok && column.Sensitive {
			sensitive[at] = true
		}
	}
	header := append(slices.Clone(run.Header), p.trans(ctx, "imports.failures.error", nil))
	protected := make([]bool, len(header))
	for i := range protected {
		protected[i] = true
	}
	var file strings.Builder
	file.WriteString("\ufeff" + r.imports.Line(header, protected))
	slices.SortFunc(failures, func(a, b importFailure) int { return a.Line - b.Line })
	for _, failure := range failures {
		cells := make([]string, len(run.Header)+1)
		for i := range run.Header {
			if i < len(failure.Cells) && !sensitive[i] {
				cells[i] = failure.Cells[i]
			}
		}
		cells[len(run.Header)] = failure.Reason
		file.WriteString(r.imports.Line(cells, protected))
	}

	return []byte(file.String())
}

// importFailures answers the link to an import's failed rows, for the user
// who started it, through this resource, in this panel and under this
// tenant, while they may import.
func (r *Resource[M, U]) importFailures(p *Panel[U], req *web.Request) *web.Response {
	if r.imports == nil {
		return web.Abort(http.StatusNotFound)
	}
	id := req.PathValue("import")
	if len(id) != 26 || !isAlphanumeric(id) || r.authorizeImport(req) != nil {
		return web.Abort(http.StatusNotFound)
	}
	if expired := p.expired(req, id); expired != nil {
		return expired
	}
	at := r.originAt(req, p)
	file, err := r.importFiles(p).Use(req).ReadStream(req, importFailuresFile(at, id))
	if err != nil {
		return web.Abort(http.StatusNotFound)
	}

	return web.Attachment(at.fileName(r.labels.Slug)+"-failures.csv", file).WithHeader("Content-Type", "text/csv; charset=utf-8")
}

// failImport deletes the import's chunks and the file of its failed rows,
// and tells the user who started it that it stopped.
func failImport[U auth.Authenticatable](ctx context.Context, p *Panel[U], resource transfers[U], run *queuedImport) error {
	disk := p.files().Use(ctx)
	if storage, ok := resource.(interface{ importFiles(*Panel[U]) files.Storage }); ok {
		disk = storage.importFiles(p).Use(ctx)
	}
	if err := disk.DeleteDirectory(ctx, run.work()); err != nil {
		return err
	}
	if err := disk.Delete(ctx, importFailuresFile(run.Origin, run.ID)); err != nil {
		return err
	}
	notification := NewNotification(p.trans(ctx, "imports.failed.title", nil)).
		Body(p.trans(ctx, "imports.failed.body", nil)).
		Status(StatusDanger)

	return p.notifyQueued(ctx, notification)
}

// importChunk is the job that writes one chunk of an import's rows.
type importChunk[U auth.Authenticatable] struct {
	Import queuedImport `json:"import"`
	Chunk  int          `json:"chunk"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job imports into.
func (j importChunk[U]) Resource() string { return j.Import.Origin.Resource }

// JobName names the job for the panel's user type.
func (importChunk[U]) JobName() string { return "halogen.imports.chunk:" + userTypeName[U]() }

// Handle writes the chunk's rows.
func (j importChunk[U]) Handle(ctx context.Context) error {
	p, resource, ctx, err := resume(ctx, j.Import.Origin, j.User)
	if err != nil {
		return jobError(err)
	}

	return jobError(resource.importChunk(ctx, p, &j.Import, j.Chunk))
}

// importDone is the callback of an import's batch. A callback runs once, and
// the queue only logs its error, so it queues importFinish, which the queue
// runs again when it fails.
type importDone[U auth.Authenticatable] struct {
	Import queuedImport `json:"import"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job imports into.
func (j importDone[U]) Resource() string { return j.Import.Origin.Resource }

// JobName names the callback for the panel's user type.
func (importDone[U]) JobName() string { return "halogen.imports.done:" + userTypeName[U]() }

// Then queues the job that writes the failed rows' file and tells the user
// what was written.
func (j importDone[U]) Then(ctx context.Context) error {
	_, err := queue.Dispatch(ctx, importFinish[U]{Import: j.Import, User: j.User})

	return err
}

// Catch queues the job that tells the user that the import stopped.
func (j importDone[U]) Catch(ctx context.Context, _ error) error {
	_, err := queue.Dispatch(ctx, importFinish[U]{Import: j.Import, Abandoned: true, User: j.User})

	return err
}

// importFinish is the job that finishes an import once its batch has run:
// it writes the failed rows' file and tells the user what was written, or,
// after a batch that failed, deletes what the import wrote and tells the
// user that it stopped.
type importFinish[U auth.Authenticatable] struct {
	Import queuedImport `json:"import"`
	// Abandoned says that the batch failed.
	Abandoned bool `json:"abandoned,omitzero"`
	User      *U   `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job imports into.
func (j importFinish[U]) Resource() string { return j.Import.Origin.Resource }

// JobName names the job for the panel's user type.
func (importFinish[U]) JobName() string { return "halogen.imports.finish:" + userTypeName[U]() }

// JobOptions retries the job.
func (importFinish[U]) JobOptions() queue.Options {
	return queue.Options{Tries: finishTries, Backoff: []time.Duration{finishBackoff}}
}

// Handle writes the failed rows' file and tells the user what was written,
// or tells them that the import stopped.
func (j importFinish[U]) Handle(ctx context.Context) error {
	if j.Abandoned {
		p, resource, req, err := restore(ctx, j.Import.Origin, j.User)
		if err != nil {
			return jobError(err)
		}
		return failImport(req.Context(), p, resource, &j.Import)
	}
	p, resource, ctx, err := resume(ctx, j.Import.Origin, j.User)
	if err != nil {
		return jobError(err)
	}

	return jobError(resource.finishImport(ctx, p, &j.Import))
}

// Failed tells the user that the import stopped, whether the panel still
// admits them or not, once the import can't be finished.
func (j importFinish[U]) Failed(ctx context.Context, _ error) error {
	if j.Abandoned {
		return nil
	}

	return importFinish[U]{Import: j.Import, Abandoned: true, User: j.User}.Handle(ctx)
}
