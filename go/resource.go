package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/url"
	"reflect"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/pagination"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// FormSchema is a resource's form, such as a *form.Form, which the resource
// resolves over its model when the panel registers.
type FormSchema interface {
	BindForm(probe *bind.Probe) (bind.Form, error)
}

// TableSchema is a resource's table, such as a *table.Table, which the
// resource resolves over its model when the panel registers.
type TableSchema interface {
	BindTable(probe *bind.Probe, title string) (bind.Table, error)
}

// Policy is what the users of type U may do with the records of a model M:
// an ability for each of a resource's operations, as the application's
// policies write them. A resource refuses to boot with a policy that leaves
// out ViewAny, Create, Update or Delete, so that no operation is open by
// omission; one that its users may all do takes an ability that returns
// nil. View may be left out: the users view the records they may update.
// Reorder decides who puts the records of a reorderable table in order, and
// such a table refuses to boot without it.
type Policy[M any, U auth.Authenticatable] struct {
	GuestViewAny func() auth.GuestAbility[U]
	GuestView    func(record *M) auth.GuestAbility[U]

	ViewAny     func() auth.Ability[U]
	Create      func() auth.Ability[U]
	View        func(record *M) auth.Ability[U]
	Update      func(record *M) auth.Ability[U]
	Delete      func(record *M) auth.Ability[U]
	Restore     func(record *M) auth.Ability[U]
	ForceDelete func(record *M) auth.Ability[U]
	Export      func() auth.Ability[U]
	Import      func() auth.Ability[U]
	// ViewActivity can further restrict a record's timeline.
	ViewActivity func(record *M) auth.Ability[U]
	// ShareViews lets a user share their views of the list with the team.
	ShareViews func() auth.Ability[U]
	Reorder    func() auth.Ability[U]
	// Discuss decides who posts in a record's discussion, those who may
	// read the record unless set.
	Discuss func(record *M) auth.Ability[U]
	// ModerateDiscussion decides who edits and deletes the others'
	// messages in a record's discussion, nobody unless set.
	ModerateDiscussion func(record *M) auth.Ability[U]
}

// Resource is a model's pages in a panel: its list, its View page, and its
// create and edit pages, for the users of type U. Its slug and labels derive
// from the model's name by the contract's naming rule, "products" and
// "product" for Product, unless it sets its own.
//
// Go infers neither type parameter from the resource's setters, so a
// resource names both:
//
//	halogen.NewResource[models.Product, models.User]()
type Resource[M any, U auth.Authenticatable] struct {
	trash               trash[M]
	withoutActivityLog  bool
	discussions         bool
	search              globalSearch[M]
	labels              Labels
	policy              Policy[M, U]
	form                func(probe *bind.Probe, p *M) (bind.Form, error)
	infolist            func(probe *bind.Probe, p *M) (bind.Infolist, error)
	navigation          resourceNavigation
	widgets             resourceWidgets
	parentBadge         func(context.Context, any) (*schema.NavigationBadge, error)
	parentType          reflect.Type
	badge               func(ctx context.Context, user *U) (*schema.NavigationBadge, error)
	table               func(probe *bind.Probe, p *M, title string) (bind.Table, error)
	query               func(query *model.Builder[M], user *U) *model.Builder[M]
	owner               func(probe *bind.Probe, p *M) (tenantOwner, error)
	shared              bool
	subscription        *bool
	simple              bool
	wholeRecords        bool
	version             func(probe *bind.Probe, p *M) (bind.Field, error)
	withoutVersionCheck bool
	withoutTransactions bool
	title               func(probe *bind.Probe, p *M) (bind.Field, error)
	exporter            func(probe *bind.Probe, p *M) (bind.Exporter, error)
	importer            func(probe *bind.Probe, p *M) (bind.Importer, error)
	rules               []columnRules[M]
	formLocked          func(ctx context.Context, record *M) (string, error)
	createRecord        func(ctx context.Context, record *M) (*M, error)
	mutateBeforeFill    func(ctx context.Context, data *form.FormData[M], record *M) error
	mutateBeforeCreate  func(ctx context.Context, data *form.FormData[M]) error
	mutateBeforeSave    func(ctx context.Context, data *form.FormData[M], record *M) error
	beforeCreate        func(ctx context.Context) error
	afterCreate         func(ctx context.Context, record *M) error
	beforeSave          func(ctx context.Context, record *M) error
	afterSave           func(ctx context.Context, record *M) error
	beforeDelete        func(ctx context.Context, record *M) error
	afterDelete         func(ctx context.Context, record *M) error
	reorderHooks        reorderHooks[M]
	stepHooks           []bind.StepHook
	managers            []registeredManager
	combineManagers     bool
	// What a create and a save show and lead to.
	createRedirect           func(record *M) RedirectPage
	editRedirect             func(record *M) RedirectPage
	createdNotification      func(ctx context.Context, record *M) (*Notification, error)
	savedNotification        func(ctx context.Context, record *M) (*Notification, error)
	maxContentWidth          schema.Width
	withoutStickyFormActions bool
	autosave                 *time.Duration
	// relation, on a relation manager's resource bound to an owner, keeps
	// its reads to the owner's related records.
	relation *relationBinding[M]
	// managed is a relation manager's resource of its related records.
	managed        bool
	activitySource *Resource[M, U]
	// in is the cluster that the resource joins, nested the parent resource
	// whose records its own live under, and subNavigation its record pages'
	// sub-navigation.
	in            *Cluster
	nested        *nesting[M, U]
	subNavigation *SubNavigation[M, U]
	// withoutCreate keeps a registration that creates nothing from offering
	// a create.
	withoutCreate bool
	// withoutView keeps a registration from showing its records' View page,
	// and withoutEdit its edit page.
	withoutView bool
	withoutEdit bool
	// store, when set, keeps the resource's records in place of a model's
	// table.
	records       *recordStore[M, U]
	heading       func(context.Context, RecordLessPage, *U) (schema.PageHeading, error)
	recordHeading func(context.Context, schema.Operation, *U, *M) (schema.PageHeading, error)
	// titleFunc words each record's title in place of its title attribute.
	titleFunc func(record *M) string
	// pluralSet and navigationSet are whether the host set the plural and
	// the navigation label, which a catalog's label doesn't derive.
	pluralSet, navigationSet bool

	// What Boot resolves, once.
	booted       bool
	bootErr      error
	keyColumn    string
	routeKey     string
	declared     schema.Resource
	inputs       []bind.Input
	adjustments  []bind.Adjustment
	disabledWhen *schema.Expr
	list         bind.Table
	indexColumns []string
	titleColumn  string
	columnRules  map[string][]func(ctx context.Context, record *M) ([]validation.Rule, error)
	ownerField   *bind.Field
	ownedBy      *tenantOwner
	parentKeys   func(key any) *db.Query
	versionField *bind.Field
	updatedAt    *bind.Field
	actions      resourceActions
	entries      resourceEntries
	export       *bind.Exporter
	imports      *bind.Importer
}

// columnRules are the rules that a resource's RulesFunc adds to the field of
// a column.
type columnRules[M any] struct {
	field func(probe *bind.Probe, p *M) (bind.Field, error)
	rules func(ctx context.Context, record *M) ([]validation.Rule, error)
}

// NewResource returns the resource of the model M for the users of type U.
func NewResource[M any, U auth.Authenticatable]() *Resource[M, U] {
	return &Resource[M, U]{labels: labelsOf(bind.TypeName(reflect.TypeFor[M]()))}
}

// Slug sets the segment of the resource's URLs, in kebab case, such as
// catalog-products.
func (r *Resource[M, U]) Slug(slug string) *Resource[M, U] {
	r.labels.Slug = slug

	return r
}

// Clone returns a copy of the resource, which a panel registers beside it
// as another registration of the same records, with a slug, labels and a
// QueryFunc of its own, such as a shelf of archived posts:
//
//	archived := posts.Clone().Slug("archived-posts").PluralModelLabel("archived posts").
//		QueryFunc(onlyArchived).WithoutCreatePage()
//
// Set the copy's own settings after Clone: what the resource sets later
// stays its own.
func (r *Resource[M, U]) Clone() *Resource[M, U] {
	clone := *r
	clone.booted, clone.bootErr = false, nil
	clone.managers = slices.Clip(r.managers)
	clone.rules = slices.Clip(r.rules)

	return &clone
}

// WithoutCreatePage keeps the resource from creating records: its list
// offers no create, and its create page and its store answer a 404.
func (r *Resource[M, U]) WithoutCreatePage() *Resource[M, U] {
	r.withoutCreate = true

	return r
}

// WithoutViewPage leaves out the records' View page: its route answers a
// 404, and the list and the edit page link to no View page.
func (r *Resource[M, U]) WithoutViewPage() *Resource[M, U] {
	r.withoutView = true

	return r
}

// WithoutEditPage leaves out the records' edit page, such as a store's that
// keeps files it can't change: its route and its save answer a 404, the
// list and the View page offer no Edit action, the list's rows lead to the
// View page, a create goes to the View page or the list, and EditURL fails.
// A resource that lists EditAction fails to boot.
func (r *Resource[M, U]) WithoutEditPage() *Resource[M, U] {
	r.withoutEdit = true

	return r
}

// hasEditPage reports whether the resource's records have an edit page.
func (r *Resource[M, U]) hasEditPage() bool {
	return !r.withoutEdit
}

// ModelLabel sets the name of one record, such as "product": words, or a
// catalog's label, which reads in the request's locale:
//
//	drafts.ModelLabel(portal.Label(PortalPost))
func (r *Resource[M, U]) ModelLabel[T i18n.Words](label T) *Resource[M, U] {
	r.labels.ModelLabel, r.labels.catalog.model = i18n.WordsOf(label)

	return r
}

// PluralModelLabel sets the name of several records, such as "products":
// words, or a catalog's label.
func (r *Resource[M, U]) PluralModelLabel[T i18n.Words](label T) *Resource[M, U] {
	r.labels.PluralModelLabel, r.labels.catalog.plural = i18n.WordsOf(label)
	r.pluralSet = true

	return r
}

// NavigationLabel sets the label of the resource's item in the panel's
// navigation, such as "Products": words, or a catalog's label.
func (r *Resource[M, U]) NavigationLabel[T i18n.Words](label T) *Resource[M, U] {
	r.labels.NavigationLabel, r.labels.catalog.navigation = i18n.WordsOf(label)
	r.navigationSet = true

	return r
}

// Policy sets what the panel's users may do with the resource's records.
func (r *Resource[M, U]) Policy(policy Policy[M, U]) *Resource[M, U] {
	r.policy = policy

	return r
}

// QueryFunc sets the resource's scope: the query that every read and write
// of its records keeps to, which narrow returns from the resource's query
// for user, such as the posts that a writer wrote:
//
//	resource.QueryFunc(func(query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
//		return query.Where("author_id", "=", user.ID)
//	})
//
// A record outside the scope is a 404, as if it didn't exist.
func (r *Resource[M, U]) QueryFunc(narrow func(query *model.Builder[M], user *U) *model.Builder[M]) *Resource[M, U] {
	r.query = narrow

	return r
}

// Simple makes the resource create and edit its records in its list's
// modal, as Filament's simple resources do, with no create or edit page:
// a write goes back to the list.
func (r *Resource[M, U]) Simple() *Resource[M, U] {
	r.simple = true

	return r
}

// Version names the integer column that holds each record's version, which
// every save increments, by a pointer into p, a probe of the model. A save
// that carries an older version than the record's writes nothing, and the
// form merges the other save's values. Without it, a record's version is its
// updated_at, when the model has one, or else a hash of the edit page's
// fields, which misses a change to a column that the form doesn't show.
func (r *Resource[M, U]) Version[V ~int | ~int32 | ~int64](field func(p *M) *V) *Resource[M, U] {
	r.version = func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) }

	return r
}

// WithoutVersionCheck lets a save write over a record whatever version it
// carries.
func (r *Resource[M, U]) WithoutVersionCheck() *Resource[M, U] {
	r.withoutVersionCheck = true

	return r
}

// WithoutDatabaseTransactions runs the resource's creates, saves and
// deletes outside the transaction that the panel's DatabaseTransactions
// wraps them in, such as a create whose AfterCreate sends mail that mustn't
// wait for a commit. A write that needs a transaction of its own still runs
// in one: a save that sends its record's version, a create or a save that
// links records through a belongs-to-many field, and a save of a form that
// FormLockedFunc locks or whose tree select leaves the record out.
func (r *Resource[M, U]) WithoutDatabaseTransactions() *Resource[M, U] {
	r.withoutTransactions = true

	return r
}

// CreateRecordFunc creates the record of the create page through write in
// place of the model's insert, such as a record that a service creates.
// write receives the record that the form's valid values fill, as
// MutateBeforeCreate changes them, with the tenant's key set, between the
// create hooks and in the create's transaction, and returns the record it
// created, which the page goes to.
func (r *Resource[M, U]) CreateRecordFunc(write func(ctx context.Context, record *M) (*M, error)) *Resource[M, U] {
	r.createRecord = write

	return r
}

// databaseTransactions reports whether the resource's writes run in a
// transaction of their own, given panel, whether the panel's do.
func (r *Resource[M, U]) databaseTransactions(panel bool) bool {
	if r.records != nil {
		return false
	}
	return panel && !r.withoutTransactions
}

// RecordTitleAttribute names the column that names each record in titles
// and messages, such as a post's headline on its edit page, by a pointer
// into p, a probe of the model, such as
// func(p *models.Post) *string { return &p.Title }. The list and the record
// pages send the column with each record, and a record's card shows it as
// its title.
func (r *Resource[M, U]) RecordTitleAttribute[V any](field func(p *M) *V) *Resource[M, U] {
	r.title = func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) }

	return r
}

// RecordTitleFunc words each record's title from what it holds, for a
// resource whose title isn't one attribute, such as a comment's "Comment by
// Ada on Rust 2027", in place of its RecordTitleAttribute: the title of its
// edit and View pages, its breadcrumbs and browser tab, the confirmations
// and toasts that name it, and its global search results. The list and the
// record pages send it with each record. A relation manager's records keep
// their own resource's titles.
func (r *Resource[M, U]) RecordTitleFunc(title func(record *M) string) *Resource[M, U] {
	r.titleFunc = title

	return r
}

// RulesFunc adds the rules that rules returns, for the user on ctx and the
// record being saved, nil on a create, to those of the form's field of the
// column that field points to in p, a probe of the model, such as a post's
// author, whom a writer may only set to themselves:
//
//	resource.RulesFunc(func(p *models.Post) *int64 { return &p.UserID },
//		func(ctx context.Context, _ *models.Post) ([]validation.Rule, error) {
//			return []validation.Rule{rule.In(auth.User[models.User](ctx).ID)}, nil
//		})
//
// The resource refuses to boot on rules of a column that no field of its
// form writes, since nothing would ever check them.
func (r *Resource[M, U]) RulesFunc[V any](field func(p *M) *V, rules func(ctx context.Context, record *M) ([]validation.Rule, error)) *Resource[M, U] {
	r.rules = append(r.rules, columnRules[M]{
		field: func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) },
		rules: rules,
	})

	return r
}

// FormLockedFunc sets why a record's form is locked for the user on ctx,
// which locked returns, or "" when it isn't, such as an issue that went
// out: its edit page shows the form read-only under the reason, and a save
// fails with a 409 and the reason before it validates anything. The save
// reads the record again with its row locked, inside its transaction, and
// asks again, so that a change that came between the two, such as a send
// that races the save, locks it too.
func (r *Resource[M, U]) FormLockedFunc(locked func(ctx context.Context, record *M) (string, error)) *Resource[M, U] {
	r.formLocked = locked

	return r
}

// formLockReason returns why record's form is locked for the user on ctx, by
// FormLockedFunc, or "" when it isn't.
func (r *Resource[M, U]) formLockReason(ctx context.Context, record any) (string, error) {
	if r.formLocked == nil {
		return "", nil
	}

	return r.formLocked(ctx, record.(*M))
}

// MutateBeforeFill sets the hook that changes the values that the edit and
// View pages start record's form with, through data, a copy of the record,
// such as a value that the page shows in another unit than the column
// stores. The record's version stays the stored record's, and a field that
// the user may not see stays out of the page.
func (r *Resource[M, U]) MutateBeforeFill(hook func(ctx context.Context, data *form.FormData[M], record *M) error) *Resource[M, U] {
	r.mutateBeforeFill = hook

	return r
}

// MutateBeforeCreate sets the hook that changes the values that a create
// writes, through data, once the form is valid and before BeforeCreate. An
// error halts the create.
func (r *Resource[M, U]) MutateBeforeCreate(hook func(ctx context.Context, data *form.FormData[M]) error) *Resource[M, U] {
	r.mutateBeforeCreate = hook

	return r
}

// MutateBeforeSave sets the hook that changes the values that a save writes
// to record, through data, once the form is valid and before BeforeSave. An
// error halts the save.
func (r *Resource[M, U]) MutateBeforeSave(hook func(ctx context.Context, data *form.FormData[M], record *M) error) *Resource[M, U] {
	r.mutateBeforeSave = hook

	return r
}

// BeforeCreate sets the hook that runs before the resource creates a
// record, once its form is valid. An error halts the create.
func (r *Resource[M, U]) BeforeCreate(hook func(ctx context.Context) error) *Resource[M, U] {
	r.beforeCreate = hook

	return r
}

// AfterCreate sets the hook that runs once the resource created record. An
// error halts the request, and rolls the create back in a panel with
// database transactions, or when the form links records through a
// belongs-to-many field.
func (r *Resource[M, U]) AfterCreate(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.afterCreate = hook

	return r
}

// BeforeSave sets the hook that runs before the resource saves record, once
// its form is valid, with the record as it is stored. An error halts the
// save.
func (r *Resource[M, U]) BeforeSave(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.beforeSave = hook

	return r
}

// AfterSave sets the hook that runs once the resource saved record. An
// error halts the request, and rolls the save back in a panel with database
// transactions, or when the save sends the record's version or the form
// links records through a belongs-to-many field.
func (r *Resource[M, U]) AfterSave(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.afterSave = hook

	return r
}

// BeforeDelete sets the hook that runs before the resource deletes record.
// An error halts the delete.
func (r *Resource[M, U]) BeforeDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.beforeDelete = hook

	return r
}

// AfterDelete sets the hook that runs once the resource deleted record, with
// the record as it was. An error halts the request, and rolls the delete
// back in a panel with database transactions.
func (r *Resource[M, U]) AfterDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.afterDelete = hook

	return r
}

// RedirectPage is where a resource's create or edit page goes once it saves
// a record. A record page that the user may not open falls back to the edit
// page, then the View page, then the list.
type RedirectPage int

// The pages that a save goes to.
const (
	// RedirectPageEdit is the saved record's edit page, where a save goes
	// unless the panel or the resource sets otherwise.
	RedirectPageEdit RedirectPage = iota
	// RedirectPageIndex is the resource's list.
	RedirectPageIndex
	// RedirectPageView is the saved record's View page.
	RedirectPageView
)

// CreatePageRedirectFunc sends the create page, once it creates a record, to
// the page that redirect gives for the record, in place of the panel's
// ResourceCreatePageRedirect. "Create & create another" still returns to the
// create page.
func (r *Resource[M, U]) CreatePageRedirectFunc(redirect func(record *M) RedirectPage) *Resource[M, U] {
	r.createRedirect = redirect

	return r
}

// EditPageRedirectFunc sends the edit page, once it saves a record, to the
// page that redirect gives for the record, in place of the panel's
// ResourceEditPageRedirect. A section's save stays on the edit page.
func (r *Resource[M, U]) EditPageRedirectFunc(redirect func(record *M) RedirectPage) *Resource[M, U] {
	r.editRedirect = redirect

	return r
}

// CreatedNotificationFunc replaces the toast of a create with the one that
// notification gives for the created record, none when it returns nil.
// Without it, the toast names the model, with the record's title and a link
// to its View page. An error fails the request once the record is created.
func (r *Resource[M, U]) CreatedNotificationFunc(notification func(ctx context.Context, record *M) (*Notification, error)) *Resource[M, U] {
	r.createdNotification = notification

	return r
}

// SavedNotificationFunc replaces the toast of a save with the one that
// notification gives for the saved record, none when it returns nil, such
// as a link to its View page from ViewURL:
//
//	posts.SavedNotificationFunc(func(ctx context.Context, post *models.Post) (*halogen.Notification, error) {
//		view, err := posts.ViewURL(ctx, post)
//		return halogen.NewNotification("Post saved").
//			Actions(halogen.NewNotificationAction("View").URL(view)), err
//	})
func (r *Resource[M, U]) SavedNotificationFunc(notification func(ctx context.Context, record *M) (*Notification, error)) *Resource[M, U] {
	r.savedNotification = notification

	return r
}

// MaxContentWidth sets how wide the content of the resource's pages is at
// most, in place of the panel's.
func (r *Resource[M, U]) MaxContentWidth(width schema.Width) *Resource[M, U] {
	r.maxContentWidth = width

	return r
}

// WithoutStickyFormActions leaves the form's buttons at the end of the
// create and edit pages, rather than in a bar at the bottom of the window
// that says whether the form has unsaved changes.
func (r *Resource[M, U]) WithoutStickyFormActions() *Resource[M, U] {
	r.withoutStickyFormActions = true

	return r
}

// Autosave saves the edit page's form on its own once the user stops
// changing it for delay, as in Autosave(5 * time.Second), under the policy,
// the rules, the hooks and the version check of a save by hand, with no
// toast. A create still waits for the user to submit it.
func (r *Resource[M, U]) Autosave(delay time.Duration) *Resource[M, U] {
	r.autosave = &delay

	return r
}

// savedToast returns the toast that the resource's hook gives record once it
// is created, or else saved, and false when it has no hook.
func (r *Resource[M, U]) savedToast(ctx context.Context, record any, created bool) (*Notification, bool, error) {
	hook := r.savedNotification
	if created {
		hook = r.createdNotification
	}
	if hook == nil {
		return nil, false, nil
	}
	toast, err := hook(ctx, record.(*M))

	return toast, true, err
}

// savedPage returns the page that the resource's hook sends record to once
// it is created, or else saved, and false when it has no hook.
func (r *Resource[M, U]) savedPage(record any, created bool) (RedirectPage, bool) {
	hook := r.editRedirect
	if created {
		hook = r.createRedirect
	}
	if hook == nil {
		return RedirectPageEdit, false
	}

	return hook(record.(*M)), true
}

// recordTitle returns record's title, its record title attribute's value as
// text, and "" for a resource without one.
func (r *Resource[M, U]) recordTitle(record any) (string, error) {
	if r.titleFunc != nil {
		return r.titleFunc(record.(*M)), nil
	}
	if r.titleColumn == "" {
		return "", nil
	}
	stored, err := wireRecord(record)
	if err != nil {
		return "", err
	}
	value := stored[r.titleColumn]
	var title string
	if json.Unmarshal(value, &title) == nil {
		return title, nil
	}
	if string(value) == "null" {
		return "", nil
	}

	return string(value), nil
}

// fillForm returns form, the create page's for the request on ctx, starting
// with the values of fill, by column, that its URL's fill[...] sets: each
// value that reads as its field's, for a field that a create writes from
// the request and that the user may see and change. Any other value is left
// out.
func (r *Resource[M, U]) fillForm(ctx context.Context, form schema.Form, fill map[string]any) (schema.Form, error) {
	if len(fill) == 0 {
		return form, nil
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return schema.Form{}, err
	}
	values := map[string]jsontext.Value{}
	for _, input := range r.inputs {
		column := input.Field.Column
		value, ok := fill[column]
		if !ok || !input.Writes(schema.OperationCreate) || input.FillOnCreate != nil || access.IsLocked(column) {
			continue
		}
		if decoded, ok := fillValue(input.WireType(), value); ok {
			values[column] = decoded
		}
	}

	return bind.Fill(form, values), nil
}

// fillValue returns value, a text or a list of texts of the query string,
// as the JSON of t, and false when it doesn't read as one.
func fillValue(t reflect.Type, value any) (jsontext.Value, bool) {
	var raw jsontext.Value
	switch value := value.(type) {
	case string:
		raw = queryJSON(t, value)
	case []string:
		list := t
		for list.Kind() == reflect.Pointer {
			list = list.Elem()
		}
		if list.Kind() != reflect.Slice {
			return nil, false
		}
		items := make([]jsontext.Value, len(value))
		for i, item := range value {
			items[i] = queryJSON(list.Elem(), item)
		}
		var err error
		if raw, err = json.Marshal(items); err != nil {
			return nil, false
		}
	}
	decoded := reflect.New(t)
	if json.Unmarshal(raw, decoded.Interface()) != nil {
		return nil, false
	}
	encoded, err := json.Marshal(decoded.Elem().Interface())

	return encoded, err == nil
}

// queryJSON returns text as the JSON of t: as it is when it reads as a t,
// as a number or a boolean does, or else as a JSON string.
func queryJSON(t reflect.Type, text string) jsontext.Value {
	if json.Unmarshal([]byte(text), reflect.New(t).Interface()) == nil {
		return jsontext.Value(text)
	}
	quoted, _ := json.Marshal(text)

	return quoted
}

// IndexURL returns the URL of the resource's list in the panel of the
// request on ctx, under its tenant.
func (r *Resource[M, U]) IndexURL(ctx context.Context) (string, error) {
	return pageURL(ctx, r, "index", "")
}

// CreateURL returns the URL of the resource's create page in the panel of
// the request on ctx, under its tenant, or of a simple resource's list that
// opens its create modal, whose form starts with the values
// that fill sets, such as the post that a comment answers:
//
//	comments.CreateURL(ctx, func(data *form.FormData[models.Comment]) {
//		data.Set(&data.Record().PostID, post.ID)
//	})
//
// A value of a field that a create doesn't write from the request, or that
// the user may not change, is left out.
func (r *Resource[M, U]) CreateURL(ctx context.Context, fill ...func(data *form.FormData[M])) (string, error) {
	location, err := pageURL(ctx, r, "create", "")
	if err != nil {
		return "", err
	}

	return r.filled(location, fill)
}

// filled returns location, a create page's URL, with the query string of
// the values that fill sets.
func (r *Resource[M, U]) filled(location string, fill []func(data *form.FormData[M])) (string, error) {
	query, err := r.fillQuery(fill)
	if err != nil || len(query) == 0 {
		return location, err
	}
	if strings.Contains(location, "?") {
		return location + "&" + query.Encode(), nil
	}

	return location + "?" + query.Encode(), nil
}

// EditURL returns the URL of record's edit page in the panel of the request
// on ctx, under its tenant, or of a simple resource's list that opens its
// edit modal.
func (r *Resource[M, U]) EditURL(ctx context.Context, record *M) (string, error) {
	if r.withoutEdit {
		return "", fmt.Errorf("halogen: the %s resource has no edit page, which WithoutEditPage leaves out", r.labels.Slug)
	}
	key, err := r.bootedKey(record)
	if err != nil {
		return "", err
	}

	return pageURL(ctx, r, "edit", key)
}

// ViewURL returns the URL of record's View page in the panel of the request
// on ctx, under its tenant.
func (r *Resource[M, U]) ViewURL(ctx context.Context, record *M) (string, error) {
	key, err := r.bootedKey(record)
	if err != nil {
		return "", err
	}

	return pageURL(ctx, r, "show", key)
}

// fillQuery returns the query string of the create page's form that fill
// starts: fill[column] for a value, as text, and fill[column][] for each
// item of a list.
func (r *Resource[M, U]) fillQuery(fill []func(data *form.FormData[M])) (url.Values, error) {
	record := new(M)
	values := &bind.FormValues{Field: func(column string) (bind.Input, bool) {
		input, ok := r.input(column, schema.OperationCreate)
		return input, ok && input.Writes(schema.OperationCreate) && input.FillOnCreate == nil
	}}
	data := form.FormDataOf(record, values)
	for _, set := range fill {
		set(data)
	}
	if values.Err != nil {
		return nil, values.Err
	}
	query := url.Values{}
	for _, input := range values.Written {
		marshaled, err := json.Marshal(input.Field.In(reflect.ValueOf(record)))
		encoded := jsontext.Value(marshaled)
		if err != nil {
			return nil, err
		}
		var items []jsontext.Value
		if encoded.Kind() == '[' && json.Unmarshal(encoded, &items) == nil {
			for _, item := range items {
				query.Add("fill["+input.Field.Column+"][]", queryText(item))
			}
			continue
		}
		query.Set("fill["+input.Field.Column+"]", queryText(encoded))
	}

	return query, nil
}

// queryText returns value, as JSON, as a query string's text: a string's
// text, nothing for null, and any other value's JSON.
func queryText(value jsontext.Value) string {
	var text string
	if json.Unmarshal(value, &text) == nil {
		return text
	}
	if string(value) == "null" {
		return ""
	}

	return string(value)
}

// Form sets the resource's create and edit form, which build returns over p,
// a probe of the model whose fields its fields point to:
//
//	resource.Form(func(p *models.Product) *form.Form {
//		return form.New(form.NewTextInput(&p.Name).Required())
//	})
func (r *Resource[M, U]) Form[F FormSchema](build func(p *M) F) *Resource[M, U] {
	r.form = func(probe *bind.Probe, p *M) (bind.Form, error) {
		probe.AllowStepHooks()
		return build(p).BindForm(probe)
	}

	return r
}

// Table sets the resource's list, which build returns over p, a probe of the
// model whose fields its columns point to:
//
//	resource.Table(func(p *models.Product) *table.Table {
//		return table.New(table.NewTextColumn(&p.Name).Searchable().Sortable())
//	})
func (r *Resource[M, U]) Table[T TableSchema](build func(p *M) T) *Resource[M, U] {
	r.table = func(probe *bind.Probe, p *M, title string) (bind.Table, error) {
		return build(p).BindTable(probe, title)
	}

	return r
}

// boot resolves the resource's form and table over its model, once.
func (r *Resource[M, U]) boot() error {
	if r.booted {
		return r.bootErr
	}
	r.booted = true
	r.bootErr = errors.Join(r.bootProblems()...)

	return r.bootErr
}

func (r *Resource[M, U]) bootProblems() []error {
	modelType := reflect.TypeFor[M]()
	if r.records == nil {
		key, err := bind.KeyColumn(modelType)
		if err != nil {
			return []error{err}
		}
		r.keyColumn, r.routeKey = key, key
		if named, ok := any(new(M)).(routeKeyNamer); ok {
			r.routeKey = named.RouteKeyName()
		}
	}
	var err error

	problems := r.policyProblems()
	probe, p := bind.NewProbe[M]()
	if r.records != nil {
		key, err := r.records.key(probe, p)
		if err != nil {
			return append(problems, fmt.Errorf("its store's key: %w", err))
		}
		r.keyColumn, r.routeKey = key.Column, key.Column
	}
	if r.title != nil {
		field, err := r.title(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its record title attribute: %w", err))
		} else {
			r.titleColumn = field.Column
		}
	}
	var form bind.Form
	if r.form != nil {
		if form, err = r.form(probe, p); err != nil {
			problems = append(problems, fmt.Errorf("its form: %w", err))
		}
	}
	var table bind.Table
	tableBound := false
	if r.table == nil {
		problems = append(problems, fmt.Errorf("it has no table: give it one with Table"))
	} else if table, err = r.table(probe, p, r.titleColumn); err != nil {
		problems = append(problems, fmt.Errorf("its table: %w", err))
	} else {
		tableBound = true
	}
	r.columnRules = map[string][]func(ctx context.Context, record *M) ([]validation.Rule, error){}
	for _, extra := range r.rules {
		field, err := extra.field(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its RulesFunc: %w", err))
			continue
		}
		if !slices.ContainsFunc(form.Inputs, func(input bind.Input) bool { return input.Field.Column == field.Column }) {
			problems = append(problems, fmt.Errorf("its RulesFunc checks the %s column, which no field of its form writes: add a field of the column to the form, or remove the rules", field.Column))
			continue
		}
		r.columnRules[field.Column] = append(r.columnRules[field.Column], extra.rules)
	}
	if !names.IsKebab(r.labels.Slug) {
		problems = append(problems, fmt.Errorf("its slug %q isn't in kebab case: set one with Slug, such as %q", r.labels.Slug, names.Kebab(r.labels.Slug)))
	}
	if r.labels.catalog.model != nil && !r.pluralSet {
		problems = append(problems, errors.New("its model label from a catalog derives no plural: give PluralModelLabel too"))
	}
	if r.labels.catalog.plural != nil && !r.navigationSet {
		problems = append(problems, errors.New("its plural model label from a catalog derives no navigation label: give NavigationLabel too"))
	}
	if r.in != nil {
		r.labels.Slug = r.in.path(r.labels.Slug)
	}
	problems = append(problems, r.nestedProblems(probe, p)...)
	problems = append(problems, r.subNavigationProblems()...)
	if r.version != nil && r.withoutVersionCheck {
		problems = append(problems, errors.New("its Version names the column that versions the records, which WithoutVersionCheck doesn't check: remove one of them"))
	}
	if r.version != nil {
		field, err := r.version(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its version's column: %w", err))
		} else {
			r.versionField = &field
		}
	}
	for _, field := range db.Fields(modelType) {
		if field.Column == "updated_at" {
			r.updatedAt = &bind.Field{Column: field.Column, Index: field.Index}
		}
	}
	for _, input := range form.Inputs {
		if input.Field.Column == "version" && !r.withoutVersionCheck {
			problems = append(problems, fmt.Errorf("its form has a field named version, the key that a save's version takes: rename its column, or opt out with WithoutVersionCheck"))
		}
		if user := reflect.TypeFor[U](); input.NarrowsFor != nil && input.NarrowsFor != user {
			problems = append(problems, fmt.Errorf("its %s field's QueryFunc narrows the options for a *%s, but the panel's users are %s: write it over *%s", input.Field.Column, input.NarrowsFor.Name(), user.Name(), user.Name()))
		}
		if _, ok := input.UniqueWhere.(func(*model.Builder[M]) *model.Builder[M]); input.UniqueWhere != nil && !ok {
			problems = append(problems, fmt.Errorf("its %s field's UniqueWhere narrows a query of another model than %s: write it over *model.Builder[%s]", input.Field.Column, modelType.Name(), modelType.Name()))
		}
	}

	problems = append(problems, checkCallbacks[M, U](table)...)
	r.inputs, r.list = form.Inputs, table
	problems = append(problems, r.bootOwnership(probe, p)...)
	problems = append(problems, r.editableProblems()...)
	if table.Reorder != nil && r.policy.Reorder == nil {
		problems = append(problems, fmt.Errorf("its table is reorderable, which its policy's Reorder decides who may do: set Reorder to the application's ability"))
	}
	if tableBound && table.Reorder == nil && (r.reorderHooks.before != nil || r.reorderHooks.after != nil) {
		problems = append(problems, fmt.Errorf("it has a reorder hook, but its table isn't reorderable: make it Reorderable, or drop BeforeReorder and AfterReorder"))
	}
	r.adjustments, r.disabledWhen, r.stepHooks = form.Adjustments, form.DisabledWhen, form.StepHooks
	// The default sort's columns are the table's to sort by, as its sortable
	// columns are.
	defaultSort := table.Schema.DefaultSortThen
	if table.Schema.DefaultSort != nil {
		defaultSort = append([]schema.DefaultSort{*table.Schema.DefaultSort}, defaultSort...)
	}
	for _, level := range defaultSort {
		if !slices.Contains(r.list.Sortable, level.Column) {
			r.list.Sortable = append(r.list.Sortable, level.Column)
		}
	}
	r.declared = schema.Resource{
		Slug:               r.labels.Slug,
		ModelLabel:         r.labels.ModelLabel,
		PluralModelLabel:   r.labels.PluralModelLabel,
		NavigationLabel:    r.labels.NavigationLabel,
		RecordRouteKeyName: r.routeKey,
		Form:               form.Schema,
		Table:              table.Schema,
		MaxContentWidth:    r.maxContentWidth,
	}
	if !r.withoutStickyFormActions {
		r.declared.FormActionsAreSticky = new(true)
	}
	if r.autosave != nil {
		if *r.autosave < 0 {
			problems = append(problems, fmt.Errorf("its autosave delay %s is negative: give the edit page a pause to wait for, such as 5 * time.Second", *r.autosave))
		}
		r.declared.Autosave = new(r.autosave.Milliseconds())
	}
	if r.titleColumn != "" {
		r.declared.RecordTitleAttribute = new(r.titleColumn)
	}
	r.indexColumns = indexColumns(r.routeKey, r.titleColumn, table.Schema)
	problems = append(problems, r.bootSearch(probe, p)...)
	problems = append(problems, r.bootTransfers(probe, p, form)...)
	problems = append(problems, r.bootActions(probe, form)...)
	problems = append(problems, r.bootTrash(probe, p)...)
	problems = append(problems, r.bootWidgets()...)
	problems = append(problems, r.bootEntries(probe, p, form.Entries)...)
	problems = append(problems, r.managerProblems()...)
	if r.records != nil {
		problems = append(problems, r.bootStore(table)...)
	}

	return problems
}

// routeKeyNamer is a model that names the column of its route key, as
// Laravel for Go's model.RouteKey reads it.
type routeKeyNamer interface {
	RouteKeyName() string
}

// policyProblems refuses a policy that leaves out an ability that the
// resource's pages need, which would let everyone whom the panel lets in do
// it. A store resource's pages and actions say what it needs beyond
// ViewAny, once they bind.
func (r *Resource[M, U]) policyProblems() []error {
	abilities := []policyNeed{{"ViewAny", r.policy.ViewAny == nil && r.policy.GuestViewAny == nil}}
	if r.records == nil {
		abilities = append(abilities,
			policyNeed{"Create", r.policy.Create == nil},
			policyNeed{"Update", r.policy.Update == nil},
			policyNeed{"Delete", r.policy.Delete == nil},
		)
	}

	return r.missingAbilities(abilities...)
}

// policyNeed is an ability of a resource's policy, and whether the policy
// leaves it out while the resource needs it.
type policyNeed struct {
	name    string
	missing bool
}

// missingAbilities refuses the abilities that the policy leaves out.
func (r *Resource[M, U]) missingAbilities(abilities ...policyNeed) []error {
	var missing []string
	for _, need := range abilities {
		if need.missing {
			missing = append(missing, need.name)
		}
	}
	if len(missing) == 0 {
		return nil
	}
	names := strings.Join(missing, ", ")
	if last := len(missing) - 1; last > 0 {
		names = strings.Join(missing[:last], ", ") + " and " + missing[last]
	}

	return []error{fmt.Errorf("its policy leaves out %s: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in", names)}
}

// indexColumns returns the attributes that the list sends of each record:
// its route key, its title attribute, and the table's columns with the
// columns of their descriptions.
func indexColumns(routeKey, title string, table schema.Table) []string {
	columns := []string{routeKey}
	if title != "" && title != routeKey {
		columns = append(columns, title)
	}
	for _, column := range table.Columns {
		for _, prop := range []string{"name", "description"} {
			var name string
			if value, ok := column.Props[prop]; ok && json.Unmarshal(value, &name) == nil && !slices.Contains(columns, name) {
				columns = append(columns, name)
			}
		}
	}

	return columns
}

// checkCallbacks returns the problems of the table's functions over the
// list's query: a filter of a query that has none, and one over another
// model or user than the resource's.
func checkCallbacks[M any, U any](table bind.Table) []error {
	var problems []error
	model, user := reflect.TypeFor[M](), reflect.TypeFor[U]()
	for _, filter := range table.Filters {
		if filter.WithoutQuery {
			problems = append(problems, fmt.Errorf("its table's %s filter applies a query that it has none of: give it one with QueryFunc", filter.Name))
		}
		if filter.Query != nil {
			problems = append(problems, filter.Query.Check("its table's "+filter.Name+" filter", model, user))
		}
	}
	for _, tab := range table.Tabs {
		if tab.Query != nil {
			problems = append(problems, tab.Query.Check("its table's "+tab.Name+" tab", model, user))
		}
	}
	if table.SearchQuery != nil {
		problems = append(problems, table.SearchQuery.Callback.Check("its table's SearchFunc", model, user))
	}
	for name, sort := range table.NamedSorts {
		if sort.Callback.Model != model {
			problems = append(problems, fmt.Errorf("its table's %s sort orders a *model.Builder[%s], but the resource lists %s: write it over *model.Builder[%s]", name, sort.Callback.Model.Name(), model.Name(), model.Name()))
		}
	}
	if table.RecordColor != nil && table.RecordColorModel != model {
		problems = append(problems, fmt.Errorf("its table's RecordColorFunc reads a *%s, but the resource lists %s: write it over *%s", table.RecordColorModel.Name(), model.Name(), model.Name()))
	}

	return problems
}

// Labels returns the resource's slug and labels.
func (r *Resource[M, U]) Labels() Labels {
	return r.labels
}

// routeKeyName returns the column whose value is a record's segment in the
// resource's URLs: the model's RouteKeyName, or its ID's column.
func (r *Resource[M, U]) routeKeyName() string {
	return r.routeKey
}

// bootedKey returns RouteKey's segment once the resource has booted, which
// reads the key's column, so a resource that a function builds afresh gives
// the URLs of the one that the panel lists.
func (r *Resource[M, U]) bootedKey(record *M) (string, error) {
	if err := r.boot(); err != nil {
		return "", err
	}

	return r.routeKeyOf(record)
}

// routeKeyOf returns the record's segment in the resource's URLs.
func (r *Resource[M, U]) routeKeyOf(record any) (string, error) {
	if r.records != nil {
		return r.storedKey(record.(*M))
	}
	key, err := model.RouteKey(record, r.routeKey)
	if err != nil {
		return "", err
	}

	return fmt.Sprint(key), nil
}

// recordKeyOf returns the record's key, as the write events carry it.
func (r *Resource[M, U]) recordKeyOf(record any) (any, error) {
	if r.records != nil {
		return columnValue(record, r.keyColumn)
	}

	return model.RouteKey(record, r.keyColumn)
}

// isSimple reports whether the resource creates and edits its records in
// its list's modal.
func (r *Resource[M, U]) isSimple() bool {
	return r.simple
}

// declaredFor returns the resource's schema as the user on ctx sees it:
// without the fields and the layouts that their VisibleFor hides, with the
// fields that their EditableFor locks read-only, and with the texts and the
// settings that the request gives the form and the table, such as their
// labels in the request's locale.
func (r *Resource[M, U]) declaredFor(ctx context.Context) (schema.Resource, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return schema.Resource{}, err
	}
	declared := r.declared
	labels := r.labels.In(ctx)
	declared.ModelLabel, declared.PluralModelLabel, declared.NavigationLabel = labels.ModelLabel, labels.PluralModelLabel, labels.NavigationLabel
	if err := r.declareActions(ctx, &declared); err != nil {
		return schema.Resource{}, err
	}
	if declared.Table, err = bind.AdjustTable(ctx, r.list.Adjustments, declared.Table); err != nil {
		return schema.Resource{}, err
	}
	list, withheld, err := r.list.For(ctx)
	if err != nil {
		return schema.Resource{}, err
	}
	declared.Table = list.Withhold(declared.Table, withheld)
	if accountflows.IsGuest(ctx) {
		return accountflows.GuestSchema(declared), nil
	}
	if r.list.Reorder != nil {
		allowed, err := isAllowed(authorizeWith(ctx, grantedWith(ctx, r.ability("reorder", false), r.policy.Reorder)))
		if err != nil {
			return schema.Resource{}, err
		}
		if !allowed {
			declared.Table.Reorderable = nil
		}
	}
	if err := r.readOnly(ctx, &declared.Table); err != nil {
		return schema.Resource{}, err
	}
	r.declareTransfers(ctx, &declared, withheld)
	declared.Form, err = r.formFor(ctx, access)

	return declared, err
}

// formFor returns the resource's form for the request on ctx, as access,
// the user's, shows its fields.
func (r *Resource[M, U]) formFor(ctx context.Context, access bind.Access) (schema.Form, error) {
	form, err := bind.Adjust(ctx, r.adjustments, r.declared.Form)
	if err != nil {
		return schema.Form{}, err
	}
	if form, err = bind.Defaults(ctx, r.inputs, access.Form(form)); err != nil {
		return schema.Form{}, err
	}

	return r.grantOptionForms(ctx, access, form)
}

// lockedForm returns the form of record's edit page for the user on ctx
// while FormLockedFunc locks it, under a warning with the reason, or while
// the form's DisabledWhen holds over the record, with every field read-only
// and no save, or nil when neither locks the record.
func (r *Resource[M, U]) lockedForm(ctx context.Context, record any) (*schema.Form, error) {
	reason, err := r.formLockReason(ctx, record)
	if err != nil {
		return nil, err
	}
	stored, err := wireRecord(record)
	if err != nil {
		return nil, err
	}
	disabled, err := r.isDisabledFor(stored)
	if err != nil || reason == "" && !disabled {
		return nil, err
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	form, err := r.formFor(ctx, access.LockAll(r.inputs))
	if err != nil {
		return nil, err
	}
	form.Locked = new(true)
	if reason != "" {
		notice, err := schema.ComponentOf(schema.BuiltinComponent{Callout: &schema.Callout{Heading: reason, Status: schema.StatusWarning}})
		if err != nil {
			return nil, err
		}
		form.Components = append([]schema.Component{notice}, form.Components...)
	}

	return &form, nil
}

// isDisabledFor reports whether the form's DisabledWhen holds over stored,
// the record that the edit page opens, as the browser reads its values.
func (r *Resource[M, U]) isDisabledFor(stored schema.ResourceRecord) (bool, error) {
	if r.disabledWhen == nil {
		return false, nil
	}
	values := make(map[string]any, len(stored))
	for column, value := range stored {
		var decoded any
		if err := json.Unmarshal(value, &decoded); err != nil {
			return false, err
		}
		values[column] = decoded
	}

	return r.disabledWhen.Evaluate(values), nil
}

// fieldAccess returns what the user on ctx may do with the form's fields.
func (r *Resource[M, U]) fieldAccess(ctx context.Context) (bind.Access, error) {
	return bind.ResolveAccess(ctx, r.inputs)
}

// scoped returns the query of the records that the user may reach in ctx's
// request: the records of its tenant, within the resource's scope.
func (r *Resource[M, U]) scoped(ctx context.Context) *model.Builder[M] {
	return r.trashScope(ctx, schema.TableQuery{})
}

func (r *Resource[M, U]) includingTrash(ctx context.Context) *model.Builder[M] {
	builder := r.scope(ctx)
	if r.relation != nil {
		builder = builder.WhereIn(r.keyColumn, r.relation.related().Select(r.keyColumn))
	}

	return builder
}

// ScopedQuery returns the query of the records that the user on ctx reaches
// through the resource in the request's panel, under its tenant, as its
// list starts from them, for a badge's count or a custom page's own query.
// The records of a resource that tenants own are those of ctx's tenant
// alone, so it fails outside a tenant, as in a command that no request
// started: enter one with the panel's InTenant.
func (r *Resource[M, U]) ScopedQuery(ctx context.Context) (*model.Builder[M], error) {
	if _, ok := tenantOf(ctx); !ok && r.ownedBy != nil {
		return nil, fmt.Errorf("halogen: the %s resource's records belong to tenants, and the context is under none: query them under a tenant's request, or enter one with the panel's InTenant", r.labels.Slug)
	}

	return r.scoped(ctx), nil
}

// scope returns the query of the records that the user may reach in ctx's
// request through the resource, of all owners for a relation manager's.
func (r *Resource[M, U]) scope(ctx context.Context) *model.Builder[M] {
	return r.narrow(ctx, model.Query[M]())
}

// narrow returns builder narrowed to the records that the user may reach in
// ctx's request through the resource, of all owners for a relation
// manager's, and to none of a resource that tenants own outside a tenant.
func (r *Resource[M, U]) narrow(ctx context.Context, builder *model.Builder[M]) *model.Builder[M] {
	tenant, ok := tenantOf(ctx)
	switch {
	case ok:
		builder = r.tenantScope(builder, tenant.Key)
	case r.ownedBy != nil:
		// Tenants own the records, and ctx is under none of them.
		builder = builder.WhereRaw("1 = 0")
	}
	if r.query != nil {
		user := auth.User[U](ctx)
		builder = builder.Scope(func(b *model.Builder[M]) *model.Builder[M] { return r.query(b, user) })
	}

	return builder
}

// tableQuery returns the list's query that req's query string asks for, as
// contract/v1/query.schema.json reads it: search, sort, filter[name], tab,
// page or cursor, and per_page, with the table's defaults where it asks for
// none, and without what the table doesn't allow.
func (r *Resource[M, U]) tableQuery(req *web.Request) schema.TableQuery {
	return listQuery(req, &r.list)
}

// listRecords returns the page of records that query asks for, within the
// resource's scope: those whose searchable columns contain each word of the
// search, that its filters and its open tab keep, in the sort's order and
// then the ID's, in the direction of the sort's last level, so that a page
// holds the same records each time, each with its route key and what the
// table's columns show, and the chips that say what its filters keep.
func (r *Resource[M, U]) listRecords(req *web.Request, query schema.TableQuery) (recordList, error) {
	if r.records != nil {
		return r.storedListing(req, query)
	}

	return r.index(req, r.trashScope(req, query), query, 0)
}

// index returns the page of scoped's records that query asks for, as Index
// does, or with a limit the first limit of them, as a page without a pager.
func (r *Resource[M, U]) index(req *web.Request, scoped *model.Builder[M], query schema.TableQuery, limit int) (recordList, error) {
	list, withheld, err := r.list.For(req)
	if err != nil {
		return recordList{}, err
	}
	query.Sort = slices.DeleteFunc(slices.Clone(query.Sort), func(level schema.SortLevel) bool { return slices.Contains(withheld, level.Name) })
	filtered := r.aggregateQueries(req, list.Aggregates)
	builder, capped, err := bind.List(req, scoped, list, rowQuery(req, list, query), r.keyColumn, filtered)
	if err != nil {
		return recordList{}, err
	}
	columns := slices.DeleteFunc(slices.Clone(r.indexColumns), func(column string) bool { return slices.Contains(withheld, column) })
	indicators, err := r.filterIndicators(req, list, query)
	if err != nil {
		return recordList{}, err
	}
	page := req.Page(int(*query.PerPage))
	var paginator json.Marshaler
	var items []M
	var scroll pagination.ScrollMetadata
	switch {
	case limit > 0:
		page.Number, page.Size = 1, limit
		simple, err := builder.SimplePaginate(req, page)
		if err != nil {
			return recordList{}, err
		}
		paginator, items = simple, simple.Items()
	case r.list.Cursor:
		cursor, err := r.cursorPage(req, builder, page, query)
		if err != nil {
			return recordList{}, err
		}
		paginator, items, scroll = cursor.WithQueryString(), cursor.Items(), cursor.ScrollMetadata()
	case r.list.Simple:
		simple, err := builder.SimplePaginate(req, page)
		if err != nil {
			return recordList{}, err
		}
		paginator, items = simple.WithQueryString(), simple.Items()
	default:
		counted, err := r.paginate(req, builder, page)
		if err != nil {
			return recordList{}, err
		}
		paginator, items = counted.WithQueryString(), counted.Items()
	}
	records, rows, err := r.listed(req, filtered, list, columns, paginator, items)

	return recordList{Records: records, scroll: scroll, Rows: rows, FilterIndicators: indicators, SearchCapped: capped}, err
}

// paginate reads page of builder's records with their total. A table with a
// CountLimit counts at most limit+1 records: past the limit, the total is
// the records known to exist, the page's and one more when another follows,
// and never less than limit+1.
func (r *Resource[M, U]) paginate(ctx context.Context, builder *model.Builder[M], page pagination.Page) (*pagination.Paginator[M], error) {
	limit := r.list.CountLimit
	if limit == 0 {
		return builder.Paginate(ctx, page)
	}
	counted, err := builder.Limit(limit + 1).Count(ctx)
	if err != nil {
		return nil, err
	}
	size := max(page.Size, 1)
	offset := page.Offset()
	items, err := builder.Offset(offset).Limit(size + 1).Get(ctx)
	if err != nil {
		return nil, err
	}
	total := counted
	if counted > limit {
		total = max(limit+1, offset+len(items))
	}
	items = items[:min(len(items), size)]

	return pagination.New(items, total, page), nil
}

// filterIndicators returns the chips that say what query's filters keep, by
// filter, of those that give them.
func (r *Resource[M, U]) filterIndicators(ctx context.Context, list *bind.Table, query schema.TableQuery) (map[string][]schema.FilterIndicator, error) {
	indicators := map[string][]schema.FilterIndicator{}
	for _, filter := range list.Filters {
		value, ok := query.Filters[filter.Name]
		if !ok || filter.Indicators == nil {
			continue
		}
		chips, err := filter.Indicators(ctx, value)
		if err != nil {
			return nil, err
		}
		if len(chips) > 0 {
			indicators[filter.Name] = chips
		}
	}

	return indicators, nil
}

// tabCounts returns how many records each tab that counts them keeps within
// the resource's scope, by tab, each counted with the tab's constraints
// alone, up to one past the table's CountLimit.
func (r *Resource[M, U]) tabCounts(ctx context.Context) (map[string]int64, error) {
	counts := map[string]int64{}
	if r.records != nil {
		return counts, nil
	}
	for _, tab := range r.list.Tabs {
		if !tab.BadgeCount {
			continue
		}
		builder, err := bind.Constrain(ctx, r.scoped(ctx), tab.Constraints)
		if err != nil {
			return nil, err
		}
		if limit := r.list.CountLimit; limit > 0 {
			builder = builder.Limit(limit + 1)
		}
		count, err := builder.Count(ctx)
		if err != nil {
			return nil, err
		}
		counts[tab.Name] = int64(count)
	}

	return counts, nil
}

// matching returns the resource's records that query's searches, filters
// and tab match, within its scope.
func (r *Resource[M, U]) matching(ctx context.Context, query schema.TableQuery) (*model.Builder[M], error) {
	list, _, err := r.list.For(ctx)
	if err != nil {
		return nil, err
	}
	builder, _, err := bind.Searches(ctx, r.trashScope(ctx, query), list, query)
	if err != nil {
		return nil, err
	}

	return bind.Narrow(ctx, builder, list, query)
}

// listed returns paginator, a page of items, as the list's records prop
// sends it, each of its records with its route key and the table's columns
// alone, and the items as the list's rows.
func (r *Resource[M, U]) listed(ctx context.Context, filtered map[string]*db.Query, list *bind.Table, columns []string, paginator json.Marshaler, items []M) (schema.Records, []any, error) {
	if err := r.loadAggregates(ctx, items, list.Aggregates, filtered); err != nil {
		return schema.Records{}, nil, err
	}
	records, data, err := bind.PageRecords(paginator)
	if err != nil {
		return schema.Records{}, nil, err
	}
	for i, record := range data {
		if err := toWire(record); err != nil {
			return schema.Records{}, nil, err
		}
		data[i] = list.Row(&items[i], record, r.rowColumns(record, columns))
		if err := r.addTitle(data[i], &items[i]); err != nil {
			return schema.Records{}, nil, err
		}
	}
	rows := make([]any, len(items))
	for i := range items {
		rows[i] = &items[i]
	}

	return records, rows, nil
}

// project returns the attributes of record that columns name, those that it
// holds.
func project(record schema.ResourceRecord, columns []string) schema.ResourceRecord {
	projected := schema.ResourceRecord{}
	for _, column := range columns {
		if value, ok := record[column]; ok {
			projected[column] = value
		}
	}

	return projected
}

// find returns the record whose route key is key, within the resource's
// scope.
func (r *Resource[M, U]) find(ctx context.Context, key string) (any, error) {
	if r.records != nil {
		return r.findStored(ctx, key)
	}
	record, err := r.includingTrash(ctx).FromRouteBy(routeValue{ctx, key}, "record", r.routeKey)
	if err != nil {
		return nil, err
	}

	return &record, r.loadLinks(ctx, &record)
}

// loadLinks loads the belongs-to-many relationships that record's form
// fields choose the records of.
func (r *Resource[M, U]) loadLinks(ctx context.Context, record *M) error {
	var relations []string
	for _, input := range r.inputs {
		if input.Link != nil {
			relations = append(relations, input.Link.Relation)
		}
	}
	if len(relations) == 0 {
		return nil
	}

	return model.Load(ctx, record, relations...)
}

// routeValue is a route key as model.FromRouteBy reads a route parameter,
// parsed into its column's type.
type routeValue struct {
	context.Context
	key string
}

// PathValue returns the route key, whichever parameter asks for it.
func (v routeValue) PathValue(string) string {
	return v.key
}

// attributes returns the record as its edit and View pages receive it for
// the user on ctx: its route key, its title attribute and the form's fields
// that they may see, by their columns, as MutateBeforeFill changes them, a
// key past JavaScript's exact integers as its text, and its version, which
// every user's page gives alike.
func (r *Resource[M, U]) attributes(ctx context.Context, record any) (schema.ResourceRecord, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	stored := record.(*M)
	attributes, err := r.editAttributes(stored)
	if err != nil {
		return nil, err
	}
	if err := r.addTitle(attributes, stored); err != nil {
		return nil, err
	}
	// A save compares the stored record's version, whatever the page shows.
	version, err := r.versionOf(stored, attributes)
	if err != nil {
		return nil, err
	}
	if r.mutateBeforeFill != nil {
		filled := *stored
		values := &bind.FormValues{Written: r.inputs}
		if err := r.mutateBeforeFill(ctx, form.FormDataOf(&filled, values), stored); err != nil {
			return nil, err
		}
		if values.Err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeFill: %w", r.labels.Slug, values.Err)
		}
		if attributes, err = r.editAttributes(&filled); err != nil {
			return nil, err
		}
		stored = &filled
	}
	if attributes, err = r.whole(stored, attributes); err != nil {
		return nil, err
	}
	access.Hide(attributes)
	encoded, err := json.Marshal(version)
	if err != nil {
		return nil, err
	}
	attributes["version"] = jsontext.Value(encoded)

	return attributes, nil
}

// addTitle adds the title that the resource's RecordTitleFunc gives record
// to attributes, which a page sends of it, under schema.RecordTitle.
func (r *Resource[M, U]) addTitle(attributes schema.ResourceRecord, record *M) error {
	if r.titleFunc == nil {
		return nil
	}
	encoded, err := json.Marshal(r.titleFunc(record))
	attributes[schema.RecordTitle] = encoded

	return err
}

// editAttributes returns the record's route key, its title attribute and its
// form's fields.
func (r *Resource[M, U]) editAttributes(record *M) (schema.ResourceRecord, error) {
	all, err := wireRecord(record)
	if err != nil {
		return nil, err
	}
	columns := []string{r.routeKey}
	if r.titleColumn != "" {
		columns = append(columns, r.titleColumn)
	}
	for _, input := range r.inputs {
		columns = append(columns, input.Field.Column)
	}
	projected := project(all, columns)
	for _, input := range r.inputs {
		if input.Format == nil {
			continue
		}
		formatted, err := input.Format(projected[input.Field.Column])
		if err != nil {
			return nil, err
		}
		if formatted == nil {
			delete(projected, input.Field.Column)
		} else {
			projected[input.Field.Column] = formatted
		}
	}

	return projected, nil
}

// authorizeViewAny returns nil when the user may list the resource's
// records, or the policy's denial.
func (r *Resource[M, U]) authorizeViewAny(ctx context.Context) error {
	return accountflows.AuthorizeList(ctx, r.policy.GuestViewAny, grantedWith(ctx, r.ability("view_any", false), r.policy.ViewAny))
}

// authorizeCreate returns nil when the user may create a record, or the
// policy's denial.
func (r *Resource[M, U]) authorizeCreate(ctx context.Context) error {
	if r.withoutCreate {
		return auth.DenyAsNotFound()
	}

	return authorizeWith(ctx, grantedWith(ctx, r.ability("create", false), r.policy.Create))
}

// authorize returns nil when the user may view, update or delete record, or
// the policy's denial, with the status and message that the policy gives it.
// A policy without View lets the users view the records they may update. A
// store's policy leaves out the abilities that its store doesn't serve, which
// nobody has.
func (r *Resource[M, U]) authorize(ctx context.Context, ability schema.RecordAbility, record any) error {
	if ability == schema.RecordAbilityView && r.withoutView {
		return auth.DenyAsNotFound()
	}
	if accountflows.IsGuest(ctx) && ability != schema.RecordAbilityView {
		return auth.Deny("Forbidden")
	}
	if r.policy.GuestView != nil && ability == schema.RecordAbilityView {
		return auth.Authorize(ctx, r.policy.GuestView(record.(*M)))
	}
	var of func(*M) auth.Ability[U]
	name := string(ability)
	switch ability {
	case schema.RecordAbilityView:
		of = r.policy.View
		if of == nil {
			of, name = r.policy.Update, string(schema.RecordAbilityUpdate)
		}
	case schema.RecordAbilityUpdate:
		of = r.policy.Update
	case schema.RecordAbilityDelete:
		of = r.policy.Delete
	default:
		return fmt.Errorf("halogen: %q is no record ability", ability)
	}
	if of == nil {
		return auth.DenyAsNotFound()
	}

	return auth.Authorize(ctx, granted(ctx, r.ability(name, true), of(record.(*M))))
}

// authorizeWith returns what ability, if any, decides for the user.
func authorizeWith[U any](ctx context.Context, ability func() auth.Ability[U]) error {
	if ability == nil {
		return nil
	}

	return auth.Authorize(ctx, ability())
}

// guestOptionLabels returns the labels of the records that record's
// relationship selects hold, as OptionLabels gives them, but those of a
// related model whose resource lists returns false for, as the related
// resource's policy denies a guest its list.
func (r *Resource[M, U]) guestOptionLabels(ctx context.Context, record any, lists func(model reflect.Type) (bool, error)) (schema.OptionLabels, error) {
	labels, err := r.optionLabels(ctx, record)
	if err != nil {
		return nil, err
	}
	for _, input := range r.inputs {
		if _, ok := labels[input.Field.Column]; !ok || input.Related == nil {
			continue
		}
		allowed, err := lists(input.Related)
		if err != nil {
			return nil, err
		}
		if !allowed {
			delete(labels, input.Field.Column)
		}
	}

	return labels, nil
}
