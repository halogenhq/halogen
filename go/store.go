package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/signature"
	"halogenhq.dev/halogen/schema"
)

// A record store keeps a resource's records elsewhere than a model's table,
// such as the files of a disk's folder or the entries of another service.
// It lists them as a [TableSource] fills a table, for the user, sorted by
// the record's key after every requested sort, so that the list keeps one
// order from page to page. What else it does is the method set of its type:
// a store that finds its records is a [StoreFinder], one that creates them a
// [StoreCreator], one that saves them a [StoreUpdater], one that deletes them
// a [StoreDeleter], one whose records carry a version a [StoreVersioner],
// and one that tells a record that is gone from one that a user may not see
// a [StoreExister]. The panel refuses to boot a resource with a page or an
// action that its store can't serve, such as an edit page over a store that
// doesn't save.
//
// Every method receives the user, so a store reaches only what the user may
// see, and a key outside that is a record it doesn't find. A store's writes
// run in no database transaction of the panel's: the store keeps its own
// writes whole.

// StoreFinder is a record store that finds a record by its key, which the
// View and edit pages and every record action read.
type StoreFinder[R, U any] interface {
	// Find returns the record whose key is key, as user may see it, or nil
	// when there is none, which answers 404.
	Find(ctx context.Context, key string, user *U) (*R, error)
}

// StoreCreator is a record store that creates a record from the form's
// data, which the Create page writes through.
type StoreCreator[R, U any] interface {
	// Create creates a record from the form's validated data, and returns
	// it.
	Create(ctx context.Context, data *form.FormData[R], user *U) (*R, error)
}

// StoreUpdater is a record store that writes the form's data over a record,
// which the edit page saves through.
type StoreUpdater[R, U any] interface {
	// Update writes the form's validated data over the record whose key is
	// key, unless its version is no longer version, the one that the edit
	// page was given: then it writes nothing and returns the current record
	// as Stale.
	Update(ctx context.Context, key, version string, data *form.FormData[R], user *U) (Stored[R], error)
}

// StoreDeleter is a record store that deletes a record, which the delete
// action runs.
type StoreDeleter[U any] interface {
	// Delete deletes the record whose key is key.
	Delete(ctx context.Context, key string, user *U) error
}

// StoreVersioner is a record store whose records carry a version (D24), such
// as a file's modification time and size, which the edit page sends back
// with its save, and which Update receives to tell whether another save
// changed the record since. Without it, the version is a hash of the record
// as the edit page shows it.
type StoreVersioner[R any] interface {
	// Version returns record's version.
	Version(record *R) string
}

// StoreExister is a record store that tells a record that is gone from one
// that the user may not see, which Find answers alike. The activity log asks
// it about each record that Find doesn't give: the entries of one that is
// gone, its deletion among them, show to those who may list the resource.
// Without it, they show to nobody, since the record may be another user's.
type StoreExister interface {
	// Exists reports whether the store holds a record whose key is key,
	// whoever may see it.
	Exists(ctx context.Context, key string) (bool, error)
}

// Stored is what a store's Update wrote: the record as it is now, and
// whether the save was stale, from a version that another save overtook, so
// that it wrote nothing and Record is the current record.
type Stored[R any] struct {
	Record *R
	Stale  bool
}

// A store as the engine reaches it, each method nil where the store's type has none.
type recordStore struct {
	// What is wrong with a Version and an Exists of another signature.
	unlikeVersioner, unlikeExister string

	name         string
	key          func(probe *bind.Probe) (bind.Field, error)
	capabilities func() SourceCapabilities
	newTable     func(key string, list bind.Table) *sourceTable
	// The record is nil when there is none.
	find func(ctx context.Context, key string) (any, error)
	// The data is a record that the values fill.
	create  func(ctx context.Context, data any, values *bind.FormValues) (any, error)
	update  func(ctx context.Context, key, version string, data any, values *bind.FormValues) (record any, stale bool, err error)
	delete  func(ctx context.Context, key string) error
	exists  func(ctx context.Context, key string) (bool, error)
	version func(record any) string
	// secret refuses rows that hold a form.Secret.
	secret error

	// What boot makes.
	table *sourceTable
}

func storeOf[R any, U auth.Authenticatable](source TableSource[R, U], key func(probe *bind.Probe, p *R) (bind.Field, error)) *recordStore {
	store := &recordStore{
		name: reflect.TypeOf(source).String(), key: resolvedOver(key), capabilities: source.Capabilities,
		newTable: func(key string, list bind.Table) *sourceTable { return newSourceTable(source, key, list) },
		secret:   secretRows(reflect.TypeFor[R]()),
	}
	if finder, ok := source.(StoreFinder[R, U]); ok {
		store.find = func(ctx context.Context, key string) (any, error) {
			record, err := finder.Find(ctx, key, auth.User[U](ctx))

			return rows.Held(record), err
		}
	}
	if creator, ok := source.(StoreCreator[R, U]); ok {
		store.create = func(ctx context.Context, data any, values *bind.FormValues) (any, error) {
			record, err := creator.Create(ctx, formDataOf(rows.As[R](data), values), auth.User[U](ctx))

			return rows.Held(record), err
		}
	}
	if updater, ok := source.(StoreUpdater[R, U]); ok {
		store.update = func(ctx context.Context, key, version string, data any, values *bind.FormValues) (any, bool, error) {
			saved, err := updater.Update(ctx, key, version, formDataOf(rows.As[R](data), values), auth.User[U](ctx))

			return rows.Held(saved.Record), saved.Stale, err
		}
	}
	if deleter, ok := source.(StoreDeleter[U]); ok {
		store.delete = func(ctx context.Context, key string) error { return deleter.Delete(ctx, key, auth.User[U](ctx)) }
	}
	if exister, ok := source.(StoreExister); ok {
		store.exists = exister.Exists
	}
	store.unlikeVersioner = signature.MismatchOfShared[StoreVersioner[R]](source, "Version(record *"+reflect.TypeFor[R]().String()+") string")
	store.unlikeExister = signature.Mismatch[StoreExister](source, "Exists(ctx context.Context, key string) (bool, error)")
	if versioner, ok := source.(StoreVersioner[R]); ok {
		store.version = valueOver(versioner.Version)
	}

	return store
}

func (r *resource) storeProblems() []error {
	store := r.stored()
	deleting, acting := false, false
	undoing := false
	var atomic []string
	for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader, placeToolbar} {
		for _, action := range bind.Actions(r.resolved.actions.bound[place]) {
			switch action.Builtin {
			case bind.BuiltinDelete:
				deleting = true
			case bind.BuiltinEdit, bind.BuiltinView:
			default:
				acting = true
			}
			undoing = undoing || action.Undoable
			if action.Atomic && !slices.Contains(atomic, action.Schema.Name) {
				atomic = append(atomic, action.Schema.Name)
			}
		}
	}
	needs := []struct {
		used, can     bool
		by, method    string
		optOut, using string
	}{
		{!r.pages.withoutView, store.find != nil, "a View page", "Find", "WithoutViewPage", "StoreFinder"},
		{!r.pages.withoutCreate, store.create != nil, "a Create page", "Create", "WithoutCreatePage", "StoreCreator"},
		{!r.pages.withoutEdit, store.find != nil, "an Edit page", "Find", "WithoutEditPage", "StoreFinder"},
		{!r.pages.withoutEdit, store.update != nil, "an Edit page", "Update", "WithoutEditPage", "StoreUpdater"},
		{deleting, store.find != nil, "a delete action", "Find", "", "StoreFinder"},
		{deleting, store.delete != nil, "a delete action", "Delete", "", "StoreDeleter"},
		{acting, store.find != nil, "a record action", "Find", "", "StoreFinder"},
		{undoing, store.update != nil, "an Undoable action", "Update", "", "StoreUpdater"},
	}
	var problems []error
	if store.unlikeVersioner != "" {
		problems = append(problems, fmt.Errorf("its store %s has %s", store.name, store.unlikeVersioner))
	}
	seen := map[string]bool{}
	for _, need := range needs {
		if !need.used || need.can {
			continue
		}
		problem := fmt.Sprintf("it has %s, which its store %s can't serve: the store has no %s method, of %s", need.by, store.name, need.method, need.using)
		if need.optOut != "" {
			problem += ". Implement it, or leave the page out with " + need.optOut
		}
		if !seen[problem] {
			seen[problem] = true
			problems = append(problems, errors.New(problem))
		}
	}
	if len(r.resolved.inputs) == 0 {
		for _, page := range []struct {
			has          bool
			name, optOut string
		}{
			{!r.pages.withoutCreate, "a Create page", "WithoutCreatePage"},
			{!r.pages.withoutEdit, "an Edit page", "WithoutEditPage"},
		} {
			if page.has {
				problems = append(problems, fmt.Errorf("it has %s, whose form has no field: give the resource a Form, or leave the page out with %s", page.name, page.optOut))
			}
		}
	}
	if store.secret != nil {
		problems = append(problems, store.secret)
	}
	for _, input := range r.resolved.inputs {
		if editsRelated(input) {
			problems = append(problems, fmt.Errorf("its store writes the record alone, not the record of its form's %s relationship: edit that record in its own resource", input.Field.Column))
		} else if input.Children != nil {
			problems = append(problems, fmt.Errorf("its store writes the record alone, not the related records of its %s repeater: repeat a list of the record's own with NewRepeater, whose items the store saves", input.Field.Column))
		} else if input.RelatedValue != nil {
			problems = append(problems, fmt.Errorf("its store writes the record alone, not the related value of its %s field, which a plugin keeps in rows of its own: keep the value in the record that the store saves", input.Field.Column))
		}
	}
	for _, name := range atomic {
		problems = append(problems, fmt.Errorf("its store has no transaction, which its %s bulk action's Atomic writes every record or none in: remove its Atomic", name))
	}

	return append(problems, r.missingAbilities(
		policyNeed{"Create", !r.pages.withoutCreate && r.policy.create == nil},
		// The View page falls back to Update without View.
		policyNeed{"Update", (!r.pages.withoutEdit || !r.pages.withoutView && r.policy.view == nil) && r.policy.update == nil},
		policyNeed{"Delete", deleting && r.policy.delete == nil},
	)...)
}

// The key column ends every sort.
func (r *resource) bootStore(table bind.Table) []error {
	store := r.stored()
	store.table = store.newTable(r.resolved.keyColumn, table)
	store.table.title = r.titleFunc
	problems := r.storeProblems()
	if err := store.table.check(store.capabilities()); err != nil {
		problems = append(problems, callsite.Within("its store "+store.name, err))
	}

	return problems
}

func (s *recordStore) findRecord(ctx context.Context, _ *resource, key string) (any, error) {
	if s.find == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	record, err := s.find(ctx, key)
	if err != nil {
		return nil, err
	}
	if record == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return record, nil
}

// A store's record has no row to lock: the store reads it again.
func (s *recordStore) findLocked(ctx context.Context, r *resource, key string) (any, error) {
	return s.findRecord(ctx, r, key)
}

func (s *recordStore) lockRecord(ctx context.Context, r *resource, record any) (any, error) {
	key, err := s.routeKeyOf(r, record)
	if err != nil {
		return nil, err
	}

	return s.findRecord(ctx, r, key)
}

func (*recordStore) routeKeyOf(r *resource, record any) (string, error) {
	key, err := columnValue(record, r.resolved.keyColumn)

	return fmt.Sprint(key), err
}

func (*recordStore) keyOf(r *resource, record any) (any, error) {
	return columnValue(record, r.resolved.keyColumn)
}

// A store's tabs count nothing.
func (*recordStore) countTabs(context.Context, *resource) (map[string]int64, error) {
	return map[string]int64{}, nil
}

func (*recordStore) inDatabase() bool { return false }

// The store gets the files' paths, never their tokens, and a store that fails leaves the uploads for another try.
func (s *recordStore) createRecord(ctx context.Context, r *resource, w write) (_ any, err error) {
	if s.create == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	written, err := r.validate(ctx, schema.OperationCreate, nil, w)
	if err != nil {
		return nil, err
	}
	uploads, err := r.storeFiles(ctx, w, &written, nil)
	if err != nil {
		return nil, err
	}
	defer func() { uploads.Settle(ctx, err) }()
	if err := r.fillOnCreate(ctx, &written); err != nil {
		return nil, err
	}
	data, values := written.scratch.Interface(), r.formValues(&written, schema.OperationCreate)
	if r.lifecycle.mutateBeforeCreate != nil {
		if err := r.lifecycle.mutateBeforeCreate(ctx, data, values, nil); err != nil {
			return nil, err
		}
		if values.Err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeCreate: %w", r.labels.Slug, values.Err)
		}
	}
	if r.lifecycle.beforeCreate != nil {
		if err := r.lifecycle.beforeCreate(ctx); err != nil {
			return nil, err
		}
	}
	if hasTranslatable(&written) {
		created := r.model.New()
		r.apply(created, written)
		if err := r.translate(ctx, created, nil, &written); err != nil {
			return nil, err
		}
	}
	writing, span := newTrace(r, w.kind.traced("store")).span(ctx, "write")
	record, err := s.create(writing, data, values)
	span.End()
	if err != nil {
		return nil, err
	}
	if record == nil {
		return nil, fmt.Errorf("halogen: the %s resource's store created no record", r.labels.Slug)
	}
	// The store holds the files, whatever a hook says from here on.
	uploads.Hold(ctx)
	uploads.Settle(ctx, nil)
	if r.lifecycle.afterCreate != nil {
		if err := r.lifecycle.afterCreate(ctx, record); err != nil {
			return nil, err
		}
	}
	changes, err := r.changes(nil, record, written)
	if err != nil {
		return nil, err
	}
	key, err := s.routeKeyOf(r, record)
	if err != nil {
		return nil, err
	}
	title, err := r.reportedTitle(ctx, record)
	if err != nil {
		return nil, err
	}

	return record, dispatchWrite(withWritten(r.logged(ctx), record), RecordCreated{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Title: title, Actor: auth.ID(ctx), Changes: changes})
}

// A store without versions is compared by a hash of the record as the edit page shows it.
func (s *recordStore) updateRecord(ctx context.Context, r *resource, stored any, w write) (err error) {
	if s.update == nil {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := r.checkFormLock(ctx, stored); err != nil {
		return err
	}
	version := w.version
	if r.withoutVersionCheck {
		version = ""
	}
	if version != "" && (s.version == nil || version == noVersion) && w.check == nil {
		if err := r.checkStoredVersion(ctx, stored, version); err != nil {
			return err
		}
	}
	written, err := r.validate(ctx, schema.OperationEdit, stored, w)
	if err != nil {
		return err
	}
	uploads, err := r.storeFiles(ctx, w, &written, stored)
	if err != nil {
		return err
	}
	defer func() { uploads.Settle(ctx, err) }()
	data, values := written.scratch.Interface(), r.formValues(&written, schema.OperationEdit)
	if r.lifecycle.mutateBeforeSave != nil {
		if err := r.lifecycle.mutateBeforeSave(ctx, data, values, stored); err != nil {
			return err
		}
		if values.Err != nil {
			return fmt.Errorf("halogen: the %s resource's MutateBeforeSave: %w", r.labels.Slug, values.Err)
		}
	}
	if r.lifecycle.beforeSave != nil {
		if err := r.lifecycle.beforeSave(ctx, stored); err != nil {
			return err
		}
	}
	if hasTranslatable(&written) {
		if err := r.translate(ctx, r.model.Copy(stored), stored, &written); err != nil {
			return err
		}
	}
	key, err := s.routeKeyOf(r, stored)
	if err != nil {
		return err
	}
	before := r.model.Copy(stored)
	writing, span := newTrace(r, w.kind.traced("update")).span(ctx, "write")
	saved, stale, err := s.update(writing, key, version, data, values)
	span.End()
	if err != nil {
		return err
	}
	if saved == nil {
		return fmt.Errorf("halogen: the %s resource's store returned no record of its save", r.labels.Slug)
	}
	if stale {
		return r.storedConflict(ctx, saved)
	}
	// The store holds the files, whatever a hook says from here on.
	uploads.Hold(ctx)
	uploads.Settle(ctx, nil)
	r.model.Set(stored, saved)
	if r.lifecycle.afterSave != nil {
		if err := r.lifecycle.afterSave(ctx, stored); err != nil {
			return err
		}
	}
	changes, err := r.changes(before, stored, written)
	if err != nil || len(changes) == 0 {
		return err
	}
	// A file's key is its name, which the save may have changed.
	if key, err = s.routeKeyOf(r, stored); err != nil {
		return err
	}
	title, err := r.reportedTitle(ctx, stored)
	if err != nil {
		return err
	}

	return dispatchWrite(withWritten(r.logged(ctx), stored), RecordUpdated{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Title: title, Actor: auth.ID(ctx), Changes: changes})
}

func (r *resource) checkStoredVersion(ctx context.Context, stored any, sent string) error {
	version, err := r.recordVersion(ctx, stored)
	if err != nil {
		return err
	}
	if version.String() == sent {
		return nil
	}

	return r.storedConflict(ctx, stored)
}

func (r *resource) storedConflict(ctx context.Context, current any) error {
	theirs, err := r.editAttributes(ctx, current)
	if err != nil {
		return err
	}
	if _, theirs, err = r.fill(ctx, current, theirs); err != nil {
		return err
	}
	version, err := r.recordVersion(ctx, current)
	if err != nil {
		return err
	}
	access, err := r.accessOn(ctx, pageReader, current)
	if err != nil {
		return err
	}
	access.Hide(theirs)
	tag, err := r.tagged(current, version)
	if err != nil {
		return err
	}

	return &conflictError{schema.Conflict{Theirs: theirs, Version: tag}, version}
}

func (s *recordStore) deleteRecord(ctx context.Context, r *resource, record any) error {
	if s.delete == nil {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	key, err := s.routeKeyOf(r, record)
	if err != nil {
		return err
	}

	return s.delete(ctx, key)
}

func (s *recordStore) versionOf(record any) (schema.StoredVersion, bool) {
	if s.version == nil {
		return schema.StoredVersion{}, false
	}

	return schema.StringVersion(s.version(record)), true
}

func (s *recordStore) listRecords(req *web.Request, r *resource, query schema.TableQuery) (recordList, error) {
	seen, err := s.seenBy(req, r)
	if err != nil {
		return recordList{}, err
	}

	return s.table.read(req, seen, query, 0)
}

func (s *recordStore) widgetRecords(req *web.Request, r *resource, scope *bind.Narrowing, query schema.TableQuery, limit int) (recordList, func() (*schema.TableSummaries, error), error) {
	if scope != nil {
		return recordList{}, nil, fmt.Errorf("halogen: the TableWidget of %s has a Scope, which narrows a model's query, and a store reads its records: remove it, and narrow them with a Filter of the table", r.labels.Slug)
	}
	seen, err := s.seenBy(req, r)
	if err != nil {
		return recordList{}, nil, err
	}
	listing, err := s.table.read(req, seen, query, limit)

	return listing, func() (*schema.TableSummaries, error) { return sourceSummaries(seen.list, listing) }, err
}

func (s *recordStore) seenBy(req *web.Request, r *resource) (*userTable, error) {
	return userTables(req, tableView{viewer: viewerOf(req, s.table.users), table: &s.table.list, without: r.keptOut(req)})
}

// summaries is the summaries of every record that query matches, as its
// first page holds them, or nil when the store pages them: a store computes
// no aggregate of its own.
func (s *recordStore) summaries(req *web.Request, r *resource, list *bind.Table, query schema.TableQuery) (schema.ColumnSummaries, error) {
	query.Page = nil
	listing, err := s.listRecords(req, r, query)
	if err != nil || isPaged(listing.Records) {
		return nil, err
	}

	return summarizeRecords(list.Summaries, recordRows(listing.Records))
}

// secretRows refuses a type of rows with an exported field that holds a
// form.Secret, since every read of a row would send it.
func secretRows(row reflect.Type) error {
	for row.Kind() == reflect.Pointer {
		row = row.Elem()
	}
	if row.Kind() != reflect.Struct {
		return nil
	}
	for field := range row.Fields() {
		held := field.Type
		for held.Kind() == reflect.Pointer || held.Kind() == reflect.Slice {
			held = held.Elem()
		}
		if field.IsExported() && held == reflect.TypeFor[form.Secret]() {
			return fmt.Errorf("its rows hold a form.Secret in %s, which the lists, the API and MCP read: keep the secret in the store, out of its rows", field.Name)
		}
	}

	return nil
}
