package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/event"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// A record store keeps a resource's records elsewhere than a model's table,
// such as the files of a disk's folder or the entries of another service.
// It lists them as a [TableSource] fills a table, for the user, sorted by
// the record's key after every requested sort, so that the list keeps one
// order from page to page. What else it does is the method set of its type:
// a store that finds its records is a [StoreFinder], one that creates them a
// [StoreCreator], one that saves them a [StoreUpdater], one that deletes them
// a [StoreDeleter], and one whose records carry a version a
// [StoreVersioner]. The panel refuses to boot a resource with a page or an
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

// Stored is what a store's Update wrote: the record as it is now, and
// whether the save was stale, from a version that another save overtook, so
// that it wrote nothing and Record is the current record.
type Stored[R any] struct {
	Record *R
	Stale  bool
}

// recordStore is a resource's store, as NewStoreResource binds it.
type recordStore[M any, U auth.Authenticatable] struct {
	source TableSource[M, U]
	key    func(probe *bind.Probe, p *M) (bind.Field, error)
	// table is the resource's table over the store, which Boot binds.
	table *SourceTable[M, U]
}

// NewStoreResource returns a resource over the records that store keeps,
// keyed by the field that key points to, which names a record in the
// resource's URLs and ends every sort of its list. Its slug and labels
// derive from R's name as a model's do, and its form, table, policy, pages
// and record actions are a model's resource's:
//
//	halogen.NewStoreResource(stores.MediaStore{}, func(f *stores.MediaFile) *string { return &f.Name }).
//		Policy(policies.Media()).WithoutCreatePage().WithoutViewPage().
//		Form(func(f *stores.MediaFile) *form.Form { return form.New(form.NewTextInput(&f.Name).Required()) }).
//		Table(func(f *stores.MediaFile) *table.Table { return table.New(table.NewTextColumn(&f.Name).Sortable()) })
//
// The store scopes its records itself, to the request's tenant too, as a
// TableSource does. Its ToolbarActions run on the records that the list
// selects, which the store finds one at a time, but an Atomic one, since a
// store has no transaction, and its actions that RequiresVersion compare
// the store's version with no row to lock. It takes none of the features
// that read a model's table, such as global search, exports and imports,
// soft deletes, relation managers, a selection of every matching record,
// and an Undoable action.
func NewStoreResource[R any, U auth.Authenticatable, K any](store TableSource[R, U], key func(p *R) *K) *Resource[R, U] {
	r := NewResource[R, U]()
	r.records = &recordStore[R, U]{source: store, key: func(probe *bind.Probe, p *R) (bind.Field, error) {
		return probe.Resolve(key(p))
	}}
	// The list offers the bulk actions that the host gives it alone.
	return r.placeActions(placeToolbar, nil)
}

// storeName returns the name of the store's type, which its problems name.
func (s *recordStore[M, U]) storeName() string {
	return reflect.TypeOf(s.source).String()
}

// storeProblems returns what the resource does with its records that its
// store can't, and what its table claims that the store can't do, each
// naming the resource's page or action, the store's missing method and the
// opt-out of a page.
func (r *Resource[M, U]) storeProblems() []error {
	store := r.records
	_, finds := store.source.(StoreFinder[M, U])
	_, creates := store.source.(StoreCreator[M, U])
	_, updates := store.source.(StoreUpdater[M, U])
	_, deletes := store.source.(StoreDeleter[U])
	deleting, acting := false, false
	var undoing, atomic []string
	for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader, placeToolbar} {
		for _, action := range bind.Actions(r.actions.bound[place]) {
			switch action.Builtin {
			case bind.BuiltinDelete:
				deleting = true
			case bind.BuiltinEdit, bind.BuiltinView:
			default:
				acting = true
			}
			if action.Undoable && !slices.Contains(undoing, action.Schema.Name) {
				undoing = append(undoing, action.Schema.Name)
			}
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
		{!r.withoutView, finds, "a View page", "Find", "WithoutViewPage", "StoreFinder"},
		{!r.withoutCreate, creates, "a Create page", "Create", "WithoutCreatePage", "StoreCreator"},
		{!r.withoutEdit, finds, "an Edit page", "Find", "WithoutEditPage", "StoreFinder"},
		{!r.withoutEdit, updates, "an Edit page", "Update", "WithoutEditPage", "StoreUpdater"},
		{deleting, finds, "a delete action", "Find", "", "StoreFinder"},
		{deleting, deletes, "a delete action", "Delete", "", "StoreDeleter"},
		{acting, finds, "a record action", "Find", "", "StoreFinder"},
	}
	var problems []error
	seen := map[string]bool{}
	for _, need := range needs {
		if !need.used || need.can {
			continue
		}
		problem := fmt.Sprintf("it has %s, which its store %s can't serve: the store has no %s method, of %s", need.by, store.storeName(), need.method, need.using)
		if need.optOut != "" {
			problem += ". Implement it, or leave the page out with " + need.optOut
		}
		if !seen[problem] {
			seen[problem] = true
			problems = append(problems, errors.New(problem))
		}
	}
	for _, name := range undoing {
		problems = append(problems, fmt.Errorf("its store's records have no model's table, whose row its %s action reads to undo its run: remove its Undoable", name))
	}
	for _, name := range atomic {
		problems = append(problems, fmt.Errorf("its store has no transaction, which its %s bulk action's Atomic writes every record or none in: remove its Atomic", name))
	}
	for _, feature := range []struct {
		used bool
		name string
	}{
		{r.search.fields != nil, "a global search"},
		{r.HasSoftDeletes(), "soft deletes"},
		{len(r.managers) > 0, "relation managers"},
		{r.owner != nil || r.shared, "a tenant's column, since the store scopes its records itself"},
	} {
		if feature.used {
			problems = append(problems, fmt.Errorf("its store's records have no model's table, which %s reads: remove it", feature.name))
		}
	}

	return problems
}

// bootStore binds the resource's table to its store, with the key column
// that ends every sort, and returns what the table claims that the store
// can't do.
func (r *Resource[M, U]) bootStore(table bind.Table) []error {
	r.records.table = &SourceTable[M, U]{source: r.records.source, key: r.keyColumn, list: table, title: r.titleFunc}
	problems := r.storeProblems()
	if err := r.records.table.check(r.records.source.Capabilities()); err != nil {
		problems = append(problems, fmt.Errorf("its store %s: %w", r.records.storeName(), err))
	}

	return problems
}

// findStored returns the record whose route key is key from the store, or a
// 404 when it finds none.
func (r *Resource[M, U]) findStored(ctx context.Context, key string) (any, error) {
	finder, ok := r.records.source.(StoreFinder[M, U])
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	record, err := finder.Find(ctx, key, auth.User[U](ctx))
	if err != nil {
		return nil, err
	}
	if record == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return record, nil
}

// storedKey returns record's key, as the store names it.
func (r *Resource[M, U]) storedKey(record *M) (string, error) {
	key, err := columnValue(record, r.keyColumn)

	return fmt.Sprint(key), err
}

// createStored validates the request's input against the create page's
// fields, and creates a record of them through the store, between the
// resource's create hooks. The store takes the paths of the files that the
// form's uploads are stored as, never their tokens, and a store that fails
// leaves the uploads for another try.
func (r *Resource[M, U]) createStored(req *web.Request) (_ any, err error) {
	creator, ok := r.records.source.(StoreCreator[M, U])
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	written, err := r.validate(req, schema.OperationCreate, nil)
	if err != nil {
		return nil, err
	}
	uploads, err := r.storeFiles(req, &written, nil)
	if err != nil {
		return nil, err
	}
	defer func() { err = uploads.Settle(req, err) }()
	if err := r.fillOnCreate(req, &written); err != nil {
		return nil, err
	}
	data, values := r.formData(&written, schema.OperationCreate)
	if r.mutateBeforeCreate != nil {
		if err := r.mutateBeforeCreate(req, data); err != nil {
			return nil, err
		}
		if values.Err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeCreate: %w", r.labels.Slug, values.Err)
		}
	}
	if r.beforeCreate != nil {
		if err := r.beforeCreate(req); err != nil {
			return nil, err
		}
	}
	record, err := creator.Create(req, data, auth.User[U](req))
	if err != nil {
		return nil, err
	}
	if record == nil {
		return nil, fmt.Errorf("halogen: the %s resource's store created no record", r.labels.Slug)
	}
	uploads.Hold(req)
	if r.afterCreate != nil {
		if err := r.afterCreate(req, record); err != nil {
			return nil, err
		}
	}
	changes, err := r.changes(nil, record, written)
	if err != nil {
		return nil, err
	}
	key, err := r.storedKey(record)
	if err != nil {
		return nil, err
	}

	return record, event.Dispatch(req, RecordCreated{Panel: panelOf(req), Resource: r.labels.Slug, Key: key, Actor: auth.ID(req), Changes: changes})
}

// updateStored validates the request's input against the edit page's
// fields and writes them over record through the store, between the
// resource's save hooks. A save that carries a version other than the
// record's, which a store without versions hashes from the record as the
// edit page shows it, or that the store finds stale, writes nothing and
// fails with a *ConflictError that holds the current record and version.
// The store takes the paths of the files that the form's uploads are stored
// as, as a create does.
func (r *Resource[M, U]) updateStored(req *web.Request, stored *M) (err error) {
	updater, ok := r.records.source.(StoreUpdater[M, U])
	if !ok {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := r.checkFormLock(req, stored); err != nil {
		return err
	}
	sent, carries, err := sentVersion(req)
	if err != nil {
		return err
	}
	_, precognitive := precognitionOf(req)
	_, versioned := r.records.source.(StoreVersioner[M])
	if carries && !versioned && !r.withoutVersionCheck && !precognitive {
		if err := r.checkStoredVersion(req, stored, sent); err != nil {
			return err
		}
	}
	written, err := r.validate(req, schema.OperationEdit, stored)
	if err != nil {
		return err
	}
	uploads, err := r.storeFiles(req, &written, stored)
	if err != nil {
		return err
	}
	defer func() { err = uploads.Settle(req, err) }()
	data, values := r.formData(&written, schema.OperationEdit)
	if r.mutateBeforeSave != nil {
		if err := r.mutateBeforeSave(req, data, stored); err != nil {
			return err
		}
		if values.Err != nil {
			return fmt.Errorf("halogen: the %s resource's MutateBeforeSave: %w", r.labels.Slug, values.Err)
		}
	}
	if r.beforeSave != nil {
		if err := r.beforeSave(req, stored); err != nil {
			return err
		}
	}
	key, err := r.storedKey(stored)
	if err != nil {
		return err
	}
	if !carries || r.withoutVersionCheck {
		sent = ""
	}
	before := *stored
	saved, err := updater.Update(req, key, sent, data, auth.User[U](req))
	if err != nil {
		return err
	}
	if saved.Record == nil {
		return fmt.Errorf("halogen: the %s resource's store returned no record of its save", r.labels.Slug)
	}
	if saved.Stale {
		return r.storedConflict(req, saved.Record)
	}
	uploads.Hold(req)
	*stored = *saved.Record
	if r.afterSave != nil {
		if err := r.afterSave(req, stored); err != nil {
			return err
		}
	}
	changes, err := r.changes(&before, stored, written)
	if err != nil || len(changes) == 0 {
		return err
	}

	return event.Dispatch(req, RecordUpdated{Panel: panelOf(req), Resource: r.labels.Slug, Key: key, Actor: auth.ID(req), Changes: changes})
}

// checkStoredVersion fails with a *ConflictError when sent isn't the
// version of stored, as the edit page shows it.
func (r *Resource[M, U]) checkStoredVersion(ctx context.Context, stored *M, sent string) error {
	attributes, err := r.editAttributes(stored)
	if err != nil {
		return err
	}
	version, err := r.versionOf(stored, attributes)
	if err != nil {
		return err
	}
	if version.String() == sent {
		return nil
	}

	return r.storedConflict(ctx, stored)
}

// storedConflict returns the conflict of a save that current, the record as
// the store keeps it now, overtook: its values of the fields that the user
// sees, and its version.
func (r *Resource[M, U]) storedConflict(ctx context.Context, current *M) error {
	theirs, err := r.editAttributes(current)
	if err != nil {
		return err
	}
	version, err := r.versionOf(current, theirs)
	if err != nil {
		return err
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return err
	}
	access.Hide(theirs)

	return &ConflictError{Conflict: schema.Conflict{Theirs: theirs, Version: version}}
}

// deleteStored deletes record through the store.
func (r *Resource[M, U]) deleteStored(ctx context.Context, record *M) error {
	deleter, ok := r.records.source.(StoreDeleter[U])
	if !ok {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	key, err := r.storedKey(record)
	if err != nil {
		return err
	}

	return deleter.Delete(ctx, key, auth.User[U](ctx))
}

// storedVersion returns record's version as its store gives it, and false
// for a store without versions.
func (r *Resource[M, U]) storedVersion(record *M) (schema.RecordVersion, bool) {
	versioner, ok := r.records.source.(StoreVersioner[M])
	if !ok {
		return schema.RecordVersion{}, false
	}

	return schema.StringVersion(versioner.Version(record)), true
}

// storedListing returns the page of the store's records that query asks for.
func (r *Resource[M, U]) storedListing(req *web.Request, query schema.TableQuery) (recordList, error) {
	return r.records.table.read(req, query, "page")
}
