package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Panel returns the application's panel whose ID is id, for code that no
// request of the panel runs, such as a webhook's handler, a command or a job:
//
//	admin, err := panels.Panel(ctx, "admin")
//
// It fails when the application registers no such panel, or one whose users
// aren't U. Inside the panel's own requests, CurrentPanel returns it.
func (Typed[U]) Panel(ctx context.Context, id string) (*Panel[U], error) {
	p, err := panelFor(ctx, id, reflect.TypeFor[U]())
	if err != nil {
		return nil, err
	}

	return &Panel[U]{p}, nil
}

// UserRecords is the records of one resource as one user reaches them, which
// [Panel.Records] opens for the application's own code. Each call goes the way
// of the panel's pages: it asks the resource's policy, keeps to its scope and
// to ctx's tenant, and shows and writes the fields that the user sees. A write
// checks the form's rules, runs the resource's hooks and dispatches its
// events.
//
// A call refuses as the page does, so a handler may return its error: a 404
// for a record outside the user's reach, an [auth.Denial] with the policy's
// message, a [web.InputError] by field, and a [StaleRecordError] for a record
// that changed since the version that the call carries.
//
// The calls that start with Check answer what the others would, and write
// nothing.
type UserRecords struct {
	user auth.Authenticatable
	of   exposed
}

// Records returns the records of the resource at path as user reaches them.
// The path is the resource's slug, such as orders, after its cluster's, or a
// nested resource's under its parent's record, such as orders/10263/items,
// whose key is escaped as in a URL:
//
//	orders, err := admin.Records(ctx, courier, "orders")
//	if err != nil {
//		return err
//	}
//	_, err = orders.Run(ctx, "mark-as-shipped", halogen.RunTarget{Key: "10263"}, nil)
//
// The policies decide what the user may do, and whether the panel admits them
// isn't asked. An owned resource has no records outside a tenant, which a
// request of the panel's is under and which [Panel.InTenant] enters elsewhere.
// Records fails with a 404 for a path of no resource and for a parent that the
// user may not view.
func (p *Panel[U]) Records(ctx context.Context, user *U, path string) (*UserRecords, error) {
	held := users.Held(user)
	if held == nil {
		return nil, fmt.Errorf("halogen: the %s panel's records are a user's: give one", p.ID())
	}
	registered, err := panelFor(ctx, p.ID(), reflect.TypeFor[U]())
	if err != nil {
		return nil, err
	}
	records := &UserRecords{user: held, of: exposed{panel: registered, at: bind.InterfaceProgram}}
	r, err := records.request(ctx)
	if err != nil {
		return nil, err
	}
	if records.of.resource, err = registered.resourceAt(r, path); err != nil {
		return nil, err
	}

	return records, nil
}

// resourceAt is the resource at path, under its parent's record for a nested one.
func (p *panel) resourceAt(r *web.Request, path string) (*resource, error) {
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	if index := slices.IndexFunc(p.resources, func(res *resource) bool { return res.labels.Slug == path && res.parent() == nil }); index >= 0 {
		return p.resources[index], nil
	}
	segments := strings.Split(path, "/")
	if len(segments) < 3 {
		return nil, notFound
	}
	parent, slug := strings.Join(segments[:len(segments)-2], "/"), segments[len(segments)-1]
	key, err := url.PathUnescape(segments[len(segments)-2])
	if err != nil {
		return nil, notFound
	}
	index := slices.IndexFunc(p.resources, func(res *resource) bool {
		return res.labels.Slug == slug && res.parent() != nil && res.parent().labels.Slug == parent
	})
	if index < 0 {
		return nil, notFound
	}

	return p.resources[index].nestUnder(r, p.base(r), key)
}

// request is the user's own request of the panel, as one of the HTTP API, under what ctx carries: its transaction, its
// locale and its tenant, when that is one of the panel's. ctx may be another user's request, or a page's, whose
// decisions, list and account flow aren't this one's.
func (u *UserRecords) request(ctx context.Context) (*web.Request, error) {
	p := u.of.panel
	if held, ok := tenantOf(ctx); !ok || p.tenancy == nil || held.Model != p.tenancy.model().String() {
		ctx = tenant.Without(ctx)
	} else {
		ctx = p.withTenant(ctx, held)
	}
	for _, key := range []any{onlyReadsKey{}, keptOutKey{}, listNamespaceKey{}, undoKey{}} {
		ctx = context.WithValue(ctx, key, nil)
	}
	ctx = p.serves(accountsession.With(ctx, nil))
	_, r, err := restoreRequest(ctx, originOf(ctx, p, ""), u.user)

	return r, err
}

// ListQuery is what [UserRecords.List] reads: what the resource's list offers,
// as [UserRecords.Schema] describes it. Anything else is an invalid query.
type ListQuery struct {
	// Tab is a tab of the list, by name.
	Tab string
	// Lens is a lens of the resource, by name, whose list takes the place of
	// the resource's, so that it goes without a Tab.
	Lens string
	// Search is the words that each record matches.
	Search string
	// Filters are the filters' values, by name.
	Filters map[string]any
	// Sort is the columns to sort by, with a comma between two and a - before
	// one in descending order.
	Sort string
	// Group is the group to list the records in, with a - before it in
	// descending order.
	Group string
	// Summaries reads the columns' summaries too.
	Summaries bool
	// PerPage is the size of the page, from 1 to 50. The list's own when it is 0.
	PerPage int
	// Cursor is the Next of the page before this one. It carries the rest of
	// the query, so that it goes alone or with Summaries.
	Cursor string
}

func (q ListQuery) values() (url.Values, error) {
	filters, err := jsonMembers(q.Filters)
	if err != nil {
		return nil, err
	}
	asked := listArguments{Tab: optional.Of(q.Tab), Lens: optional.Of(q.Lens), Search: optional.Of(q.Search), Filters: filters, Sort: optional.Of(q.Sort), Group: optional.Of(q.Group)}
	if q.PerPage != 0 {
		asked.PerPage = &q.PerPage
	}

	return asked.query(), nil
}

func jsonMembers(values map[string]any) (map[string]jsontext.Value, error) {
	members := make(map[string]jsontext.Value, len(values))
	for name, value := range values {
		var err error
		if members[name], err = json.Marshal(value); err != nil {
			return nil, err
		}
	}

	return members, nil
}

// RecordList is a page of [UserRecords.List].
type RecordList struct {
	// Records are the page's, in the list's order.
	Records []ListedRecord
	// Count is how many records match, however the list pages them. nil for a
	// store that doesn't count its records.
	Count *int64
	// IsCountCapped is whether more records match than Count, the most that
	// the list counts up to.
	IsCountCapped bool
	// Next is the Cursor of the next page, which lasts an hour, or "" on the
	// last.
	Next string
	// Groups are those of the page's records, when the query asks for a group.
	Groups []schema.RecordGroup
	// Summaries are those of the page and of every record that matches, when
	// the query asks for them.
	Summaries *schema.TableSummaries
}

// ListedRecord is a record of a [RecordList].
type ListedRecord struct {
	// Key is the record's route key.
	Key string `json:"key"`
	// Title is the record's title, nil when the list holds none.
	Title *string `json:"title"`
	// Attributes are the values of the columns that the user sees, by name.
	Attributes schema.ResourceRecord `json:"attributes"`
	// Version is the record's version where an action of the list requires one,
	// which the run sends back, and the zero value elsewhere.
	Version schema.StoredVersion `json:"version,omitzero"`
}

// List returns the page of the records that query asks for, as the resource's
// list shows them, up to 50.
func (u *UserRecords) List(ctx context.Context, query ListQuery) (*RecordList, error) {
	r, err := u.request(ctx)
	if err != nil {
		return nil, err
	}
	if err := u.of.resource.authorizeViewAny(r); err != nil {
		return nil, err
	}
	asked, err := query.values()
	if err != nil {
		return nil, err
	}
	var cursor *string
	if query.Cursor != "" {
		cursor = &query.Cursor
	}

	listed, _, err := u.of.listPage(r, asked, cursor, query.Summaries)

	return listed, err
}

// RecordValues is a record as its View page shows it to the user.
type RecordValues struct {
	// Key is the record's route key.
	Key string
	// Title is the record's title.
	Title string
	// Attributes are the values of the infolist's entries, or else of the
	// form's fields, by name.
	Attributes schema.ResourceRecord
	// Version is the record's version, which a write carries so that it never
	// overwrites another's. It is the zero value for a resource
	// WithoutVersionCheck.
	Version schema.StoredVersion
	// Related are the records that its foreign keys name, of those that the
	// user reaches.
	Related []RelatedRecord
}

// RelatedRecord is a record that a foreign key of a [RecordValues] names.
type RelatedRecord struct {
	// Field is the foreign key's column.
	Field string `json:"field"`
	// Resource is the slug of the related record's resource.
	Resource string `json:"resource"`
	// Key is the related record's route key.
	Key string `json:"key"`
}

// Read returns the record of key as its View page shows it.
func (u *UserRecords) Read(ctx context.Context, key string) (*RecordValues, error) {
	r, err := u.request(ctx)
	if err != nil {
		return nil, err
	}
	read, err := u.of.read(r, key)
	if err != nil {
		return nil, err
	}
	values := &RecordValues{Key: read.key, Attributes: read.attributes}
	if !u.of.resource.withoutVersionCheck {
		values.Version = read.version
	}
	if values.Title, err = u.of.title(r, read.record); err != nil {
		return nil, err
	}
	values.Related, err = u.of.related(r, read.record, func(related *resource, one any) (bool, error) {
		if related.isNested() {
			return false, nil
		}
		if listed, err := isAllowed(related.authorizeViewAny(r)); !listed {
			return false, err
		}
		return isAllowed(related.authorize(r, schema.RecordAbilityView, one))
	})

	return values, err
}

// WrittenRecord is a record that a create or an update wrote.
type WrittenRecord struct {
	// Key is the record's route key, which the write may have changed.
	Key string
	// Title is the record's title.
	Title string
}

func (u *UserRecords) written(ctx context.Context, record any) (*WrittenRecord, error) {
	key, err := u.of.resource.routeKeyOf(record)
	if err != nil {
		return nil, err
	}
	title, err := u.of.title(ctx, record)

	return &WrittenRecord{Key: key, Title: title}, err
}

// Create creates a record from values, by the name of each field of the form.
// A value that the form doesn't take from the user is invalid, and so is any
// create of a form that requires a file, which only the panel's pages send.
func (u *UserRecords) Create(ctx context.Context, values map[string]any) (*WrittenRecord, error) {
	r, record, err := u.create(ctx, values, nil)
	if err != nil {
		return nil, err
	}

	return u.written(r, record)
}

// CheckCreate answers what [UserRecords.Create] would of values, without
// creating the record: the policy, the form's rules and the records that its
// relationships choose.
func (u *UserRecords) CheckCreate(ctx context.Context, values map[string]any) error {
	_, _, err := u.create(ctx, values, &validate.Precognition{})

	return checked(err)
}

func (u *UserRecords) create(ctx context.Context, values map[string]any, check *validate.Precognition) (*web.Request, any, error) {
	r, err := u.request(ctx)
	if err != nil {
		return nil, nil, err
	}
	body, err := jsonObject(values)
	if err != nil {
		return nil, nil, err
	}
	record, err := u.of.create(r, body, check)

	return r, record, err
}

// A nil map is an object without members, where JSON would have it null.
func jsonObject(values map[string]any) (jsontext.Value, error) {
	members, err := jsonMembers(values)
	if err != nil {
		return nil, err
	}

	return json.Marshal(members)
}

// checked is the answer of a write that stops once its input is valid.
func checked(err error) error {
	switch {
	case errors.Is(err, errPrecognitionValid):
		return nil
	case err == nil:
		return errors.New("halogen: a check wrote: a resource's writes must stop once the input is valid")
	}

	return err
}

// Update saves the fields of values on the record of key and leaves the others
// as they are. It fails with a [StaleRecordError] when the record isn't at
// version, the one that Read gave, and with the zero version it saves whatever
// another save wrote since.
func (u *UserRecords) Update(ctx context.Context, key string, version schema.StoredVersion, values map[string]any) (*WrittenRecord, error) {
	r, record, err := u.update(ctx, key, version, values, nil)
	if err != nil {
		return nil, err
	}

	return u.written(r, record)
}

// CheckUpdate answers what [UserRecords.Update] would of values on the record
// of key, without saving them: the policy, the form's lock, its rules and the
// records that its relationships choose. A save since version is no conflict
// until the update runs.
func (u *UserRecords) CheckUpdate(ctx context.Context, key string, version schema.StoredVersion, values map[string]any) error {
	_, _, err := u.update(ctx, key, version, values, &validate.Precognition{})

	return checked(err)
}

func (u *UserRecords) update(ctx context.Context, key string, version schema.StoredVersion, values map[string]any, check *validate.Precognition) (*web.Request, any, error) {
	r, err := u.request(ctx)
	if err != nil {
		return nil, nil, err
	}
	body, err := jsonObject(values)
	if err != nil {
		return nil, nil, err
	}
	record, err := u.of.resource.find(r, key)
	if err != nil {
		return nil, nil, err
	}
	err = u.of.update(r, record, body, version.String(), check)
	if conflict, ok := errors.AsType[*conflictError](err); ok {
		stale := u.changedSinceOpened(r)
		stale.Version, stale.Values = conflict.version, conflict.Conflict.Theirs
		err = stale
	}

	return r, record, err
}

// StaleRecordError is the 409 of a call on a record that changed since the
// version that the call carries, which read or wrote nothing.
type StaleRecordError struct {
	// Version is the version that the record has, which the next call carries.
	// It is the zero value when several records of a run changed.
	Version schema.StoredVersion
	// Values are, after an update, what the record holds in the form's fields
	// that the user reads.
	Values schema.ResourceRecord
	cause  error
}

// Error says that the record changed, in the locale of the call.
func (e *StaleRecordError) Error() string { return e.cause.Error() }

// Unwrap returns the 409 that a handler answers.
func (e *StaleRecordError) Unwrap() error { return e.cause }

func (u *UserRecords) changedSinceOpened(r *web.Request) *StaleRecordError {
	label := u.of.resource.Labels().In(r).ModelLabel
	message := u.of.panel.trans(r, "actions.changed_since_opened", map[string]string{"label": label})

	return &StaleRecordError{cause: web.Errorf(http.StatusConflict, "%s", message)}
}

// Delete deletes the record of key, as the resource's Delete action does. It
// fails with a [StaleRecordError] when the record isn't at version, and with
// the zero version it deletes the record whatever another save wrote.
func (u *UserRecords) Delete(ctx context.Context, key string, version schema.StoredVersion) error {
	r, run, err := u.readyDelete(ctx, key, version)
	if err != nil {
		return err
	}
	err = run()
	if errors.Is(err, errStale) {
		return u.stale(r, key)
	}

	return err
}

// CheckDelete answers what [UserRecords.Delete] would, without deleting the
// record.
func (u *UserRecords) CheckDelete(ctx context.Context, key string, version schema.StoredVersion) error {
	_, _, err := u.readyDelete(ctx, key, version)

	return err
}

func (u *UserRecords) readyDelete(ctx context.Context, key string, version schema.StoredVersion) (*web.Request, func() error, error) {
	r, err := u.request(ctx)
	if err != nil {
		return nil, nil, err
	}
	record, err := u.of.resource.find(r, key)
	if err != nil {
		return nil, nil, err
	}
	sent := version.String()
	if u.of.resource.withoutVersionCheck {
		sent = ""
	}
	run, err := u.of.readyDelete(r, record, sent)
	if err != nil || sent == "" {
		return r, run, err
	}
	current, err := u.of.resource.formVersion(r, record)
	if err == nil && current.String() != sent {
		err = u.stale(r, key)
	}

	return r, run, err
}

// stale is the refusal of a delete or a run on the record of key, with the version that it has.
func (u *UserRecords) stale(r *web.Request, key string) error {
	record, err := u.of.resource.find(r, key)
	if err != nil {
		return err
	}
	stale := u.changedSinceOpened(r)
	stale.Version, err = u.of.resource.formVersion(r, record)
	if err != nil {
		return err
	}

	return stale
}

// RunTarget is what [UserRecords.Run] runs an action on: one record, the
// records of a selection, or the resource itself for the zero value.
type RunTarget struct {
	// Key is the route key of the record that a record action runs on.
	Key string
	// Version is the version at which the run expects the record, or the zero
	// value to run on it whatever it is.
	Version schema.StoredVersion
	// Selection is the records that a bulk action runs on.
	Selection *RecordSelection
}

// RecordSelection is the records of a bulk action's run: those of Keys, or with
// All every record that the list matches, as the fields after it narrow it.
type RecordSelection struct {
	// Keys are the records' route keys.
	Keys []string
	// Versions are the versions at which the run expects the records of Keys,
	// by route key. It runs on one without a version whatever it is.
	Versions map[string]schema.StoredVersion
	// All selects the records that the list matches.
	All bool
	// Tab is a tab of the list, by name.
	Tab string
	// Lens is a lens of the resource, by name, whose list takes the place of
	// the resource's, so that it goes without a Tab.
	Lens string
	// Search is the words that each record matches.
	Search string
	// Filters are the filters' values, by name.
	Filters map[string]any
	// Except are the route keys of the records to leave out.
	Except []string
}

// RunResult is what a run did.
type RunResult struct {
	// Outcomes are what the run did with each record, none for a run on the
	// resource and for a queued one.
	Outcomes []schema.RecordOutcome
	// Data is the data that the action's result carries, as JSON, or nil.
	Data jsontext.Value
	// Batch is the batch of the jobs that run a queued action, on Records
	// records, or "".
	Batch   string
	Records int
}

// Run runs the action named name on target with input, the values of its modal
// by the name of each field. A bulk action answers the outcome of each record:
// one that the policy refuses fails alone.
//
// It fails with a 404 when no action of that name runs on target, and with a
// [StaleRecordError], before it runs on any record, when one isn't at its
// version. Only the panel's pages run an action that asks for a password,
// which is a 423 here, and one that answers with a file or with values to
// reveal, which is a 406. One on the queue leaves its file in the user's
// notifications.
func (u *UserRecords) Run(ctx context.Context, name string, target RunTarget, input map[string]any) (*RunResult, error) {
	r, run, ready, err := u.ready(ctx, name, target, input, false)
	if err != nil {
		return nil, err
	}
	ran, err := ready.run()
	if err != nil {
		return nil, u.refused(r, run, err)
	}
	result := &RunResult{Outcomes: ran.outcomes, Data: ran.data, Batch: ran.batch, Records: ran.records}
	if result.Data.Kind() == 'n' {
		result.Data = nil
	}

	return result, nil
}

// CheckRun answers what [UserRecords.Run] would of the call itself, without
// running the action: whether the user may run it, the records' versions and
// the input. It counts no run against the action's rate limit, and returns the
// action as the user is offered it.
func (u *UserRecords) CheckRun(ctx context.Context, name string, target RunTarget, input map[string]any) (*ExposedAction, error) {
	r, run, ready, err := u.ready(ctx, name, target, input, true)
	if err != nil {
		return nil, err
	}
	offered, err := u.described(r, ready.action, run.target)

	return &offered, err
}

// offeredRun is a run that its checks let through.
type offeredRun struct {
	readyRun
	action *bind.Action
}

func (u *UserRecords) ready(ctx context.Context, name string, target RunTarget, input map[string]any, asks bool) (*web.Request, programRun, offeredRun, error) {
	var none offeredRun
	r, err := u.request(ctx)
	if err != nil {
		return nil, programRun{}, none, err
	}
	run, err := target.run()
	if err != nil {
		return nil, run, none, err
	}
	run.asks = asks
	if run.target == runsOnRecords {
		if err := u.of.resource.authorizeViewAny(r); err != nil {
			return nil, run, none, err
		}
	}
	action, err := u.of.action(name, run.target)
	if err != nil {
		return nil, run, none, err
	}
	values, err := jsonObject(input)
	if err != nil {
		return nil, run, none, err
	}
	ready, err := u.of.ready(r, action, run, values)
	if err != nil {
		return nil, run, none, u.refused(r, run, err)
	}

	return r, run, offeredRun{ready, action}, nil
}

func (t RunTarget) run() (programRun, error) {
	selected := t.Selection
	switch {
	case selected == nil && t.Key == "":
		return programRun{target: runsOnResource}, nil
	case selected == nil:
		version := t.Version.String()
		return programRun{target: runsOnRecord, key: t.Key, versions: sentVersions{
			sent: version != "",
			of:   func(string) (string, bool) { return version, true },
		}}, nil
	case t.Key != "":
		return programRun{}, errors.New("halogen: a run is on a Key or on a Selection, not on both")
	}
	narrows := selected.Tab != "" || selected.Lens != "" || selected.Search != "" || len(selected.Filters) > 0 || len(selected.Except) > 0
	if selected.All && len(selected.Keys) > 0 || !selected.All && narrows {
		return programRun{}, errors.New("halogen: a selection is its Keys, or All as Tab or Lens, Search, Filters and Except narrow it")
	}
	filters, err := jsonMembers(selected.Filters)
	if err != nil {
		return programRun{}, err
	}

	return programRun{
		target: runsOnRecords,
		selection: programSelection{
			keys: selected.Keys, all: selected.All, filters: filters, except: selected.Except,
			search: optional.Of(selected.Search), tab: optional.Of(selected.Tab), lens: optional.Of(selected.Lens),
		},
		versions: sentVersions{sent: len(selected.Versions) > 0, of: func(key string) (string, bool) {
			version, ok := selected.Versions[key]
			return version.String(), ok
		}},
	}, nil
}

// refused names the input's fields as the modal does, and a record that changed as a StaleRecordError.
func (u *UserRecords) refused(r *web.Request, run programRun, err error) error {
	if changed, ok := errors.AsType[*changedVersion](err); ok {
		if run.target == runsOnRecord {
			return u.stale(r, run.key)
		}
		return &StaleRecordError{cause: changed.cause}
	}
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		return err
	}
	fields := slices.Clone(invalid.Fields)
	for i := range fields {
		fields[i].Field = strings.TrimPrefix(fields[i].Field, "input.")
	}

	return &web.InputError{Fields: fields}
}
