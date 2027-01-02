package halogen

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/rate"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/csvfile"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// A minute, for one user.
var importLimit = rate.PerMinute(5)

// WorkbookImports lets the panel's imports, its plugins' among them, read
// the first sheet of an Excel workbook beside a CSV file, with reader, the
// one of package imports/xlsx:
//
//	panel.WorkbookImports(xlsx.Reader{})
//
// Without it, an import refuses a workbook as unreadable, and the
// application builds without the workbook's library.
func (p *Panel[U]) WorkbookImports(reader imports.WorkbookReader) *Panel[U] {
	p.engine.checks.sets("WorkbookImports")
	if reader != nil {
		p.engine.workbooks = workbookReader{reader: reader}
	}

	return p
}

type workbookReader struct {
	reader imports.WorkbookReader
}

func (w workbookReader) ReadWorkbook(data []byte, limits bind.ImportLimits) ([][]string, error) {
	return w.reader.ReadWorkbook(data, imports.Limits(limits))
}

type importBody struct {
	File    *web.Upload        `json:"file"`
	Mapping map[string]*string `json:"mapping"`
	// As JSON, since a form's body sends each value as text.
	Options string `json:"options"`
}

type queuedImport struct {
	ID        string         `json:"id"`
	Origin    origin         `json:"origin"`
	Slug      string         `json:"slug"`
	LogName   string         `json:"logName,omitzero"`
	Header    []string       `json:"header"`
	Positions map[string]int `json:"positions"`
	Rows      int            `json:"rows"`
	Chunks    int            `json:"chunks"`
	ChunkSize int            `json:"chunkSize"`
	Disk      string         `json:"disk,omitzero"`
	// The valid options, as chosenOptions returns them.
	Options jsontext.Value `json:"options,omitzero"`

	// The import as the options change it, once a chunk has read them.
	with *bind.Importer
	// The form's fields, whose options have their labels in the reader's language.
	fields map[string]schema.Component
}

func (r *resource) importerOf(ctx context.Context, run *queuedImport) (*bind.Importer, error) {
	if run.with != nil {
		return run.with, nil
	}
	with, err := importWith(r.resolved.imports, run.Options)
	if err != nil {
		return nil, err
	}
	locales, _ := bind.ContentLocalesOf(ctx)
	run.with = with.InLocales(locales.Available)

	return run.with, nil
}

func (r *resource) importFields(ctx context.Context, run *queuedImport) (map[string]schema.Component, error) {
	if run.fields == nil {
		form, err := bind.Adjust(ctx, r.resolved.adjustments, r.resolved.declared.Form)
		if err != nil {
			return nil, err
		}
		run.fields = bind.FormFields(form.Components)
	}

	return run.fields, nil
}

// The import with its translatable columns in the content locales of ctx.
func (r *resource) importsIn(ctx context.Context) *bind.Importer {
	locales, _ := bind.ContentLocalesOf(ctx)

	return r.resolved.imports.InLocales(locales.Available)
}

// importOptions returns the options of an import's request, whose body is a form, as chosenOptions does.
func importOptions(ctx context.Context, options *bind.DialogOptions, sent string) (jsontext.Value, error) {
	held := jsontext.Value(sent)
	if sent != "" && (!held.IsValid() || held.Kind() != '{') {
		return nil, web.Errorf(http.StatusBadRequest, "The import's options aren't a JSON object.")
	}

	return chosenOptions(ctx, options, held)
}

type importLine struct {
	Line  int      `json:"line"`
	Cells []string `json:"cells"`
}

type importFailure struct {
	Line   int      `json:"line"`
	Cells  []string `json:"cells"`
	Reason string   `json:"reason"`
}

func (i *queuedImport) work() string {
	return i.Origin.directory() + "/imports/" + i.ID
}

func importFailuresFile(at origin, id string) string {
	return at.directory() + "/" + id + "-failures.csv"
}

func (r *resource) importExample(p *panel, req *web.Request) *web.Response {
	if r.resolved.imports == nil {
		return web.Abort(http.StatusNotFound)
	}
	if err := r.authorizeImport(req); err != nil {
		return web.Fail(err)
	}
	importer := r.importsIn(req)
	labels, examples := importer.Labels(req), make([]string, len(importer.Columns))
	protected := make([]bool, len(importer.Columns))
	for i, column := range importer.Columns {
		protected[i] = true
		if column.Example != nil {
			examples[i] = *column.Example
		}
	}
	file := csvfile.BOM + csvfile.Line(labels, protected) + csvfile.Line(examples, protected)

	return web.Attachment(r.originAt(req, p).fileName()+"-example.csv", strings.NewReader(file)).WithHeader("Content-Type", "text/csv; charset=utf-8")
}

func (r *resource) storeImport(p *panel, req *web.Request) *web.Response {
	if r.resolved.imports == nil {
		return web.Abort(http.StatusNotFound)
	}
	if err := r.authorizeImport(req); err != nil {
		return web.Fail(err)
	}
	if asked := p.optionsAsked(req, r.resolved.imports.Options); asked != nil {
		return asked
	}
	if _, err := rate.Attempt(req, "halogen.imports:"+files.Owner(auth.ID(req)), importLimit); err != nil {
		return web.Fail(err)
	}
	body, err := req.Bind[importBody]()
	if err != nil {
		return web.Fail(err)
	}
	options, err := importOptions(req.Context(), r.resolved.imports.Options, body.Options)
	if err != nil {
		return web.Fail(err)
	}
	rows, err := r.readImport(req, p, body.File)
	if err != nil {
		return web.Fail(err)
	}
	positions, unmapped := r.importsIn(req).Map(req, rows[0], body.Mapping)
	if len(unmapped) > 0 {
		return web.Fail(refuseMapping(req, p, unmapped))
	}
	slug := r.labels.Slug
	run := queuedImport{
		ID:        str.ULID(),
		Origin:    r.originAt(req, p),
		Slug:      slug,
		LogName:   r.logName(),
		Header:    rows[0],
		Positions: positions,
		Rows:      len(rows) - 1,
		ChunkSize: r.resolved.imports.ChunkSize,
		Disk:      r.importFiles(p).Disk,
		Options:   options,
	}
	disk := run.storage().Use(req)
	for chunk := range slices.Chunk(rows[1:], r.resolved.imports.ChunkSize) {
		lines := make([]importLine, len(chunk))
		for i, cells := range chunk {
			lines[i] = importLine{Line: run.Chunks*r.resolved.imports.ChunkSize + i + 2 + r.resolved.imports.HeaderOffset, Cells: cells}
		}
		encoded, err := json.Marshal(lines)
		if err != nil {
			return web.Fail(err)
		}
		if err := disk.Put(req, run.chunkFile(run.Chunks), encoded); err != nil {
			return web.Fail(err)
		}
		run.Chunks++
	}
	if err := startImport(req, p, run, r.labels.In(req).NavigationLabel); err != nil {
		return web.Fail(err)
	}
	dispatch(r.logged(req), ImportStarted{Panel: p.path, Resource: slug, Actor: auth.ID(req), Rows: run.Rows})

	return web.Back()
}

func refuseMapping(ctx context.Context, p *panel, unmapped []bind.Unmapped) error {
	var invalid validation.Errors
	for _, column := range unmapped {
		message := p.trans(ctx, "imports.mapping.required", map[string]string{"column": column.Message(ctx)})
		if column.Repeated != "" {
			message = p.trans(ctx, "imports.mapping.repeated", map[string]string{"header": column.Repeated})
		}
		invalid.Add("mapping."+column.Name, message)
	}

	return &web.InputError{Fields: invalid}
}

// halogentest.ImportRow runs it in a test.
func (p *panel) writeImportRow(ctx context.Context, tenant, resource string, user any, headers, cells []string, mapping map[string]string, options any) (bool, string, error) {
	importer, ok := user.(auth.Authenticatable)
	if !ok {
		return false, "", fmt.Errorf("halogen: the %s panel's users are %s, not %T", p.id, p.users.Type(), user)
	}
	at := origin{Panel: p.id, Tenant: tenant, Resource: resource}
	p, moves, ctx, err := resume(ctx, at, importer, bind.BuiltinImport)
	if err != nil {
		return false, "", err
	}
	at.Owner = auth.ID(ctx)
	if tenant, ok := tenantOf(ctx); ok {
		at.TenantKey = fmt.Sprint(tenant.Key)
	}
	chosen := make(map[string]*string, len(mapping))
	for column, header := range mapping {
		chosen[column] = &header
	}

	return moves.importOne(ctx, p, at, headers, cells, chosen, options)
}

func (r *resource) importOne(ctx context.Context, p *panel, at origin, headers, cells []string, mapping map[string]*string, options any) (bool, string, error) {
	if r.resolved.imports == nil {
		return false, "", web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := r.authorizeImport(ctx); err != nil {
		return false, "", err
	}
	positions, unmapped := r.importsIn(ctx).Map(ctx, headers, mapping)
	if len(unmapped) > 0 {
		return false, "", refuseMapping(ctx, p, unmapped)
	}
	var sent string
	if options != nil {
		encoded, err := json.Marshal(options)
		if err != nil {
			return false, "", err
		}
		sent = string(encoded)
	}
	chosen, err := importOptions(ctx, r.resolved.imports.Options, sent)
	if err != nil {
		return false, "", err
	}

	return r.importRow(ctx, p, &queuedImport{Origin: at, Header: headers, Positions: positions, Options: chosen}, nil, cells)
}

func refuseFile(message string) error {
	var invalid validation.Errors
	invalid.Add("file", message)

	return &web.InputError{Fields: invalid}
}

func (r *resource) readImport(ctx context.Context, p *panel, upload *web.Upload) ([][]string, error) {
	if upload == nil {
		return nil, refuseFile(p.trans(ctx, "imports.file.unreadable", nil))
	}
	file, err := upload.Open()
	if err != nil {
		return nil, err
	}
	data, err := io.ReadAll(io.LimitReader(file, r.resolved.imports.MaxBytes+1))
	if closeErr := file.Close(); err == nil {
		err = closeErr
	}
	if err != nil {
		return nil, err
	}
	rows, err := r.resolved.imports.Read(data, p.workbooks)
	refused, ok := errors.AsType[*bind.ImportRefusal](err)
	switch {
	case ok:
		replace := map[string]string{}
		switch refused.Reason {
		case "too_large":
			replace["max"] = strconv.FormatInt(max(r.resolved.imports.MaxBytes>>20, 1), 10)
		case "too_large_unpacked":
			replace["max"] = strconv.FormatInt(max(r.resolved.imports.MaxUnpackedBytes>>20, 1), 10)
		case "too_many_rows":
			replace["max"] = strconv.Itoa(r.resolved.imports.MaxRows)
		case "too_many_columns":
			replace["max"] = "200"
		}
		return nil, refuseFile(p.trans(ctx, "imports.file."+refused.Reason, replace))
	case err != nil:
		return nil, err
	}

	return rows, nil
}

func (r *resource) importFiles(p *panel) files.Storage {
	if r.resolved.imports != nil && r.resolved.imports.Disk != "" {
		return files.Storage{Disk: r.resolved.imports.Disk}
	}

	return p.files()
}

type importedRow struct {
	importID string
	line     int
}

// The rows that an earlier try of the chunk wrote are skipped.
func (r *resource) importChunk(ctx context.Context, p *panel, run *queuedImport, chunk int) error {
	if err := r.authorizeImport(ctx); err != nil {
		return err
	}
	disk := run.storage().Use(ctx)
	stored, err := disk.Get(ctx, run.chunkFile(chunk))
	if err != nil {
		return err
	}
	var lines []importLine
	if err := json.Unmarshal(stored, &lines); err != nil {
		return err
	}
	first := chunk * run.ChunkSize
	positions := make([]int, len(lines))
	for i := range lines {
		positions[i] = first + i
	}
	written, err := db.Table(importedRowsTable).Where("import_id", "=", run.ID).WhereIn("line", positions).Pluck[int64](ctx, "line")
	if err != nil {
		return err
	}
	failures := []importFailure{}
	for i, line := range lines {
		if slices.Contains(written, int64(positions[i])) {
			continue
		}
		imported, reason, err := r.importRow(ctx, p, run, &importedRow{importID: run.ID, line: positions[i]}, line.Cells)
		if err != nil {
			if isTransient(ctx, err) {
				return err
			}
			laravel.Report(ctx, err)
			reason = p.trans(ctx, "imports.row.failed", nil)
		}
		if !imported {
			failures = append(failures, importFailure{Line: line.Line, Cells: line.Cells, Reason: reason})
		}
	}
	encoded, err := json.Marshal(failures)
	if err != nil {
		return err
	}

	return disk.Put(ctx, run.resultFile(chunk), encoded)
}

// Another try may write a row that failed so. Any other failure would meet it again.
func isTransient(ctx context.Context, err error) bool {
	switch db.FailureOf(err) {
	case db.Deadlock, db.LockTimeout, db.LostConnection, db.ConnectionFailure, db.MissingDatabase:
		return true
	default:
		_, unlocked := errors.AsType[*lockError](err)

		return unlocked || ctx.Err() != nil
	}
}

func (r *resource) importRow(ctx context.Context, p *panel, run *queuedImport, row *importedRow, cells []string) (imported bool, reason string, err error) {
	importer, err := r.importerOf(ctx, run)
	if err != nil {
		return false, "", err
	}
	fields, err := r.importFields(ctx, run)
	if err != nil {
		return false, "", err
	}
	zone := i18n.Timezone(ctx)
	defer func() {
		if reason != "" {
			reason = bind.Conceal(reason, sensitiveTexts(importer, run, fields, cells, zone))
		}
	}()
	input := map[string]jsontext.Value{}
	// A translatable field's locales gather into its map, which the form's write takes as an edit's: the locales
	// that the file leaves out keep their values.
	translations := map[string]map[string]jsontext.Value{}
	for _, column := range importer.Columns {
		at, ok := run.Positions[column.Name]
		if !ok || at >= len(cells) {
			continue
		}
		// A plugin's related value reads its own cell, as its field takes it.
		if field, _ := r.input(column.Name, schema.OperationCreate); field.RelatedValue != nil {
			if column.IgnoreBlank && strings.TrimSpace(cells[at]) == "" {
				continue
			}
			value, err := field.RelatedValue.Import(ctx, cells[at])
			if err != nil {
				if reason, ok := r.rowReason(ctx, p, err); ok {
					return false, reason, nil
				}
				return false, "", err
			}
			encoded, err := json.Marshal(value)
			if err != nil {
				return false, "", err
			}
			input[column.Name] = encoded
			continue
		}
		value, writes, err := column.Value(cells[at], fields[column.Name], zone)
		if refused, ok := errors.AsType[*bind.CellRefusal](err); ok {
			return false, p.trans(ctx, refused.Key, map[string]string{"column": run.Header[at], "value": refused.Value, "currency": refused.Currency}), nil
		}
		if err != nil {
			return false, "", err
		}
		if !writes {
			continue
		}
		if column.Locale != nil {
			if translations[column.Field] == nil {
				translations[column.Field] = map[string]jsontext.Value{}
			}
			translations[column.Field][column.Locale.Code] = value
			continue
		}
		if column.Related != nil && value.Kind() != 'n' {
			value, err = r.relatedKeys(ctx, column, value)
			if unmatched, ok := errors.AsType[*titleError](err); ok {
				return false, p.trans(ctx, unmatched.key, map[string]string{"column": run.Header[at], "value": unmatched.title}), nil
			}
			if err != nil {
				return false, "", err
			}
		}
		input[column.Name] = value
	}
	for field, locales := range translations {
		if input[field], err = json.Marshal(locales); err != nil {
			return false, "", err
		}
	}
	resolve := r.resolved.imports.Resolve
	if resolve == "" || len(input[resolve]) == 0 || input[resolve].Kind() == 'n' {
		return r.writeImported(ctx, p, importer, input, nil, row)
	}
	value, err := r.writtenValue(ctx, resolve, input[resolve])
	// A value that the field can't take matches no record, and the create's
	// validation says why. Neither does one that the cleaning leaves nothing
	// of: a query for it would find the first record without a value.
	if err != nil || holdsNothing(value) {
		return r.writeImported(ctx, p, importer, input, nil, row)
	}
	// Rows of chunks that run at once, and of imports that overlap, find
	// and create their record one at a time, so that two rows of one record
	// create it once.
	identity := sha256.Sum256(fmt.Appendf(nil, "%s\x00%s\x00%s\x00%s\x00%s\x00%s\x00%v", run.Origin.Panel, run.Origin.TenantKey, run.Origin.Resource, run.Origin.Record, run.Origin.Relation, resolve, value))
	var held, written bool
	locked := cache.Lock("halogen.imports.record:"+hex.EncodeToString(identity[:]), importRowLock).BlockRun(ctx, importRowLock, func(ctx context.Context) error {
		held = true
		reading, span := newTrace(r, "import").span(ctx, "query")
		found, err := r.scoped(ctx).Where(resolve, "=", value).Limit(2).Get(reading)
		span.End()
		if err != nil {
			return err
		}
		if len(found) > 1 {
			reason = p.trans(ctx, "imports.row.several_records", nil)

			return nil
		}
		var record any
		if len(found) > 0 {
			record = found[0]
		}
		written, reason, err = r.writeImported(ctx, p, importer, input, record, row)
		return err
	})
	if locked != nil && !held {
		return false, "", &lockError{locked}
	}

	return written, reason, locked
}

func sensitiveTexts(importer *bind.Importer, run *queuedImport, fields map[string]schema.Component, cells []string, zone *time.Location) []string {
	var texts []string
	for _, column := range importer.Columns {
		if at, ok := run.Positions[column.Name]; ok && at < len(cells) && column.Sensitive {
			texts = append(texts, column.Spellings(cells[at], fields[column.Name], zone)...)
		}
	}

	return texts
}

const importRowLock = time.Minute

// The row wrote nothing: another one held its record for too long, or the cache is away.
type lockError struct{ err error }

func (e *lockError) Error() string {
	return "halogen: the import couldn't lock the record of a row: " + e.err.Error()
}

// A queued import's row is recorded in the transaction that writes it, so that no retry writes it twice.
func (r *resource) writeImported(ctx context.Context, p *panel, importer *bind.Importer, input map[string]jsontext.Value, record any, row *importedRow) (bool, string, error) {
	if record == nil && importer.UpdateOnly {
		return false, p.trans(ctx, "imports.row.no_record", nil), nil
	}
	if record == nil {
		for column, value := range importer.Fill {
			encoded, err := json.Marshal(value)
			if err != nil {
				return false, "", err
			}
			input[column] = encoded
		}
	}
	imported := write{kind: writeImport, values: input}
	save := func(ctx context.Context) error {
		if err := r.authorizeImported(ctx, record); err != nil {
			return err
		}
		if record == nil {
			_, err := r.store(ctx, imported)
			return err
		}
		return r.update(ctx, record, imported)
	}
	var err error
	switch {
	case row != nil:
		err = db.Transaction(ctx, func(ctx context.Context) error {
			if err := save(ctx); err != nil {
				return err
			}
			return db.Table(importedRowsTable).Insert(ctx, db.Values{"import_id": row.importID, "line": row.line})
		})
	case r.databaseTransactions(p.databaseTransactions):
		err = db.Transaction(ctx, save)
	default:
		err = save(ctx)
	}
	if err == nil {
		return true, "", nil
	}
	if reason, ok := r.rowReason(ctx, p, err); ok {
		return false, reason, nil
	}

	return false, "", err
}

func (r *resource) authorizeImported(ctx context.Context, record any) error {
	ctx, span := newTrace(r, "import").span(ctx, "authorize")
	defer span.End()
	if record == nil {
		return r.authorizeCreate(ctx)
	}

	return r.authorize(ctx, schema.RecordAbilityUpdate, record)
}

// The import finds its record by the value as the field stores it, such as an address lowercased.
func (r *resource) writtenValue(ctx context.Context, column string, value jsontext.Value) (any, error) {
	field, ok := r.input(column, schema.OperationCreate)
	var state any
	if err := json.Unmarshal(value, &state); err != nil || !ok {
		return state, err
	}
	// The decoded value rounds an integer past 2^53, so only one that the field cleans is encoded again.
	cleaned := value
	if field.Clean != nil {
		if kept := field.Clean(ctx, state); !reflect.DeepEqual(kept, state) {
			var err error
			if cleaned, err = json.Marshal(kept); err != nil {
				return nil, err
			}
		}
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

func holdsNothing(value any) bool {
	held := reflect.ValueOf(value)

	return !held.IsValid() || held.Kind() == reflect.Pointer && held.IsNil() || held.Kind() == reflect.String && held.Len() == 0
}

// Not one related record has the title. key is the message that says so.
type titleError struct{ key, title string }

func (e *titleError) Error() string {
	return fmt.Sprintf("halogen: %s for the title %q", e.key, e.title)
}

// relatedKeys returns the key of the record whose title value holds, or those of several titles.
func (r *resource) relatedKeys(ctx context.Context, column bind.ImportColumn, value jsontext.Value) (jsontext.Value, error) {
	if !column.Related.Several {
		var title string
		if err := json.Unmarshal(value, &title); err != nil {
			return nil, err
		}
		key, err := r.relatedKey(ctx, column, title)
		if err != nil {
			return nil, err
		}
		return json.Marshal(key)
	}
	var titles []string
	if err := json.Unmarshal(value, &titles); err != nil {
		return nil, err
	}
	// The form refuses more than its field takes, before a query looks for each.
	if field, _ := r.input(column.Name, schema.OperationCreate); field.Link != nil && len(titles) > field.Link.MaxItems {
		return value, nil
	}
	keys := make([]string, 0, len(titles))
	for _, title := range titles {
		key, err := r.relatedKey(ctx, column, title)
		if err != nil {
			return nil, err
		}
		if text := fmt.Sprint(key); !slices.Contains(keys, text) {
			keys = append(keys, text)
		}
	}

	return json.Marshal(keys)
}

func (r *resource) relatedKey(ctx context.Context, column bind.ImportColumn, title string) (any, error) {
	titles := []string{title}
	if column.Fallback != nil {
		titles = append(titles, *column.Fallback)
	}
	related := column.Related
	var scoped *resource
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		scoped, _ = panel.resourceOf(related.Model)
	}
	for _, named := range titles {
		var keys []any
		var err error
		if scoped != nil {
			keys, err = scoped.keysByTitle(ctx, related.Title, related.Key, named)
		} else {
			keys, err = db.Table(related.Table).Where(related.Title, "=", named).Limit(2).Pluck[any](ctx, related.Key)
		}
		if err != nil {
			return nil, err
		}
		if len(keys) > 1 {
			return nil, &titleError{key: "imports.row.several_match", title: named}
		}
		if len(keys) > 0 {
			key := keys[0]
			if text, ok := key.([]byte); ok {
				key = string(text)
			}
			return key, nil
		}
	}

	return nil, &titleError{key: "imports.row.no_match", title: title}
}

func (r *resource) keysByTitle(ctx context.Context, title, key, value string) ([]any, error) {
	return r.scoped(ctx).Where(title, "=", value).Limit(2).Pluck(ctx, key)
}

func (r *resource) rowReason(ctx context.Context, p *panel, err error) (string, bool) {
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
		// The framework words an error for a request alone.
		if request, failed := http.NewRequestWithContext(ctx, http.MethodPost, "/", nil); failed == nil {
			return web.PublicMessage(builtRequest(request), err), true
		}
	}

	return p.trans(ctx, "imports.row.failed", nil), false
}

// A retry after the notification does nothing.
func (r *resource) finishImport(ctx context.Context, p *panel, run *queuedImport) error {
	disk := run.storage().Use(ctx)
	notified := run.work() + "/notified"
	done, err := disk.Exists(ctx, notified)
	if err != nil || done {
		return err
	}
	var failures []importFailure
	for chunk := range run.Chunks {
		failed, err := run.failuresOf(ctx, chunk)
		if err != nil {
			return err
		}
		failures = append(failures, failed...)
	}
	written := run.Rows - len(failures)
	notification := NewNotification(p.trans(ctx, "imports.completed.title", nil)).Status(schema.StatusSuccess)
	body := p.transChoice(ctx, "imports.completed.body", written)
	if failed := len(failures); failed > 0 {
		if err := disk.Put(ctx, importFailuresFile(run.Origin, run.ID), r.failuresCSV(ctx, p, run, failures)); err != nil {
			return err
		}
		link, err := urls.Route(ctx, p.transferRoute(run.Origin, importsRoute+".failures"), run.Origin.routeParams("import", run.ID)...)
		if err != nil {
			return err
		}
		body += " " + p.transChoice(ctx, "imports.completed.failed", failed)
		notification.Status(schema.StatusWarning).Actions(NewNotificationAction(p.trans(ctx, "imports.completed.download_failures", nil)).URL(link).OpenURLInNewTab().MarkAsRead())
	}
	if err := p.tellRun(ctx, run.Origin, run.ID, notification.Body(body)); err != nil {
		return err
	}
	run.tellEnd(ctx, ImportEndFinished)

	return disk.Put(ctx, notified, nil)
}

func (r *resource) failuresCSV(ctx context.Context, p *panel, run *queuedImport, failures []importFailure) []byte {
	read, sensitive := map[int]bool{}, map[int]bool{}
	for _, column := range r.importsIn(ctx).Columns {
		if at, ok := run.Positions[column.Name]; ok {
			read[at], sensitive[at] = true, sensitive[at] || column.Sensitive
		}
	}
	reason := p.trans(ctx, "imports.failures.error", nil)
	// A file of failed rows that comes back has their old reasons, in the language that it was made in.
	var reasons []string
	for _, locale := range p.languages.translator.Locales() {
		reasons = append(reasons, p.trans(lang.WithLocale(ctx, locale), "imports.failures.error", nil))
	}
	var header []string
	var columns []int
	for at, name := range run.Header {
		if !sensitive[at] && (read[at] || !slices.Contains(reasons, strings.TrimSpace(name))) {
			header, columns = append(header, name), append(columns, at)
		}
	}
	protected := slices.Repeat([]bool{true}, len(columns)+1)
	var file strings.Builder
	file.WriteString(csvfile.BOM + csvfile.Line(append(header, reason), protected))
	slices.SortFunc(failures, func(a, b importFailure) int { return a.Line - b.Line })
	for _, failure := range failures {
		cells := make([]string, len(columns), len(columns)+1)
		for i, at := range columns {
			if at < len(failure.Cells) {
				cells[i] = failure.Cells[at]
			}
		}
		file.WriteString(csvfile.Line(append(cells, failure.Reason), protected))
	}

	return []byte(file.String())
}

// Another user's import, or one under another panel, tenant or list, is a 404, and of two clicks at once the store
// retries the run once.
func (r *resource) retryImport(p *panel, req *web.Request) *web.Response {
	if r.resolved.imports == nil {
		return web.Abort(http.StatusNotFound)
	}
	if err := r.authorizeImport(req); err != nil {
		return web.Fail(err)
	}
	id := req.PathValue("import")
	if len(id) != 26 || !isAlphanumeric(id) {
		return web.Abort(http.StatusNotFound)
	}
	if _, err := rate.Attempt(req, "halogen.imports:"+files.Owner(auth.ID(req)), importLimit); err != nil {
		return web.Fail(err)
	}
	im := queuedImport{ID: id, Origin: r.originAt(req, p), Disk: r.importFiles(p).Disk}
	run, found, err := findImportRun(req, id)
	if err != nil {
		return web.Fail(err)
	}
	if !found || run.list != im.uniqueKey() {
		return web.Abort(http.StatusNotFound)
	}
	kept, err := im.storage().Use(req).Exists(req, im.chunkFile(0))
	if err != nil {
		return web.Fail(err)
	}
	resumed := kept && !run.status.Ended()
	if kept && run.status == workflow.Failed {
		if resumed, err = p.retryImportRun(req, im, run, r.labels.In(req).NavigationLabel); err != nil {
			return web.Fail(err)
		}
	}
	if !resumed {
		NewNotification(p.trans(req, "imports.not_resumed.title", nil)).
			Body(p.trans(req, "imports.not_resumed.body", nil)).
			Status(schema.StatusWarning).
			send(req)
	}

	return web.Back()
}

// Another click that retried the run meanwhile resumed it too, and a run that the store purged can't be.
func (p *panel) retryImportRun(req *web.Request, im queuedImport, run importRun, label string) (bool, error) {
	var retried, waits bool
	err := im.inTurn(req, func(ctx context.Context, going workflow.RunID) (err error) {
		retried, waits = going == run.id, going != "" && going != run.id
		if going != "" {
			return nil
		}
		retried, err = p.followImport(ctx, im, label, run.rows, func(ctx context.Context) (bool, error) {
			return workflow.Retry(ctx, run.id)
		})
		return err
	})
	if err == nil && waits {
		err = refuseFile(p.trans(req, "imports.file.running", nil))
	}

	return retried, err
}

func (r *resource) importFailures(p *panel, req *web.Request) *web.Response {
	if r.resolved.imports == nil {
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

	return web.DiskDownload(r.importFiles(p).Use(req), importFailuresFile(at, id), at.fileName()+"-failures.csv").
		WithHeader("Content-Type", "text/csv; charset=utf-8")
}
