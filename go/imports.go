package halogen

import (
	"bytes"
	"context"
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

	"go.laravel.com/auth"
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
	return filesDirectory + "/" + files.Owner(i.Origin.Owner) + "/" + i.Origin.Resource + "/imports/" + i.ID
}

func importFailuresFile(owner, slug, id string) string {
	return filesDirectory + "/" + files.Owner(owner) + "/" + slug + "/" + id + "-failures.csv"
}

// importExample answers GET {resource}/imports/example with a CSV file of
// the import's columns' labels and examples, each kept from running as a
// formula.
func (r *Resource[M, U]) importExample(_ *Panel[U], req *web.Request) *web.Response {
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

	return web.Attachment(r.labels.Slug+"-example.csv", strings.NewReader(file)).WithHeader("Content-Type", "text/csv; charset=utf-8")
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
		var invalid validation.Errors
		for _, column := range missing {
			invalid.Add("mapping."+column.Name, p.trans(req, "imports.mapping.required", map[string]string{"column": column.Label}))
		}
		return web.Fail(&web.InputError{Fields: invalid})
	}
	slug := r.labels.Slug
	run := queuedImport{ID: str.ULID(), Origin: originOf(req, p, slug), Header: rows[0], Positions: positions, Rows: len(rows) - 1}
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
	NewNotification(p.trans(req, "imports.queued.title", nil)).
		Body(p.transChoice(req, "imports.queued.body", run.Rows)).
		Status(StatusInfo).
		send(req)

	return web.Back()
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
// import's ResolveRecord column finds, with the file's columns alone, or
// creates one with the import's FillOnCreate values, as the resource's form
// does, with its policy, validation, hooks and events. It returns false
// with the reason that a row failed, or an error that isn't the row's.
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
	var record *M
	if resolve := r.imports.Resolve; resolve != "" && len(input[resolve]) > 0 && input[resolve].Kind() != 'n' {
		value, err := r.writtenValue(ctx, resolve, input[resolve])
		if err != nil {
			// A value that the field can't take matches no record, and the
			// create's validation says why.
			value = nil
		}
		found, err := r.scoped(ctx).Where(resolve, "=", value).Limit(1).Get(ctx)
		if err != nil {
			return false, "", err
		}
		if len(found) > 0 {
			record = &found[0]
		}
	}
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
		req := jobRequest(request)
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
// model whose title is value, or the fallback's when none is.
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
	for _, title := range titles {
		keys, err := db.Table(related.Table).Where(related.Title, "=", title).Limit(1).Pluck[any](ctx, related.Key)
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

// finishImport writes the file of the rows that failed, if any, deletes
// the chunks, and tells the user who started the import what it wrote.
func (r *Resource[M, U]) finishImport(ctx context.Context, p *Panel[U], run *queuedImport) error {
	disk := r.importFiles(p).Use(ctx)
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
		if err := disk.Put(ctx, importFailuresFile(run.Origin.Owner, run.Origin.Resource, run.ID), r.failuresCSV(ctx, p, run, failures)); err != nil {
			return err
		}
		link, err := urls.Route(ctx, p.routeName(r.labels.Slug, importsRoute+".failures"), routeParams(ctx, "import", run.ID)...)
		if err != nil {
			return err
		}
		body += " " + p.transChoice(ctx, "imports.completed.failed", failed)
		notification.Status(StatusWarning).Actions(NewNotificationAction(p.trans(ctx, "imports.completed.download_failures", nil)).URL(link).OpenURLInNewTab().MarkAsRead())
	}
	if err := disk.DeleteDirectory(ctx, run.work()); err != nil {
		return err
	}

	return p.notifyQueued(ctx, notification.Body(body))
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
// who started it, while they may import.
func (r *Resource[M, U]) importFailures(p *Panel[U], req *web.Request) *web.Response {
	if r.imports == nil {
		return web.Abort(http.StatusNotFound)
	}
	id := req.PathValue("import")
	if len(id) != 26 || !isAlphanumeric(id) || r.authorizeImport(req) != nil {
		return web.Abort(http.StatusNotFound)
	}
	file, err := r.importFiles(p).Use(req).ReadStream(req, importFailuresFile(auth.ID(req), r.labels.Slug, id))
	if err != nil {
		return web.Abort(http.StatusNotFound)
	}

	return web.Attachment(r.labels.Slug+"-failures.csv", file).WithHeader("Content-Type", "text/csv; charset=utf-8")
}

// failImport deletes the import's chunks and tells the user who started it
// that it stopped.
func failImport[U auth.Authenticatable](ctx context.Context, p *Panel[U], resource transfers[U], run *queuedImport) error {
	disk := p.files().Use(ctx)
	if storage, ok := resource.(interface{ importFiles(*Panel[U]) files.Storage }); ok {
		disk = storage.importFiles(p).Use(ctx)
	}
	if err := disk.DeleteDirectory(ctx, run.work()); err != nil {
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

// importDone is the callback of an import's batch: it tells the user what
// the import wrote, or that it stopped.
type importDone[U auth.Authenticatable] struct {
	Import queuedImport `json:"import"`
	User   *U           `json:"user" queue:"model"`
}

// Resource returns the slug of the resource that the job imports into.
func (j importDone[U]) Resource() string { return j.Import.Origin.Resource }

// JobName names the callback for the panel's user type.
func (importDone[U]) JobName() string { return "halogen.imports.done:" + userTypeName[U]() }

// Then writes the failed rows' file and tells the user what was written.
func (j importDone[U]) Then(ctx context.Context) error {
	p, resource, ctx, err := resume(ctx, j.Import.Origin, j.User)
	if err != nil {
		return err
	}

	return resource.finishImport(ctx, p, &j.Import)
}

// Catch tells the user that the import stopped.
func (j importDone[U]) Catch(ctx context.Context, _ error) error {
	p, resource, ctx, err := resume(ctx, j.Import.Origin, j.User)
	if err != nil {
		return err
	}

	return failImport(ctx, p, resource, &j.Import)
}
