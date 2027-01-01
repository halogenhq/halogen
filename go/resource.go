package halogen

import (
	"cmp"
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

	laravel "go.laravel.com"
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
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// FormSchema is a resource's form, such as a *form.Form, which the resource
// resolves over its model when the panel registers.
type FormSchema interface {
	formBinder
}

// TableSchema is a resource's table, such as a *table.Table, which the
// resource resolves over its model when the panel registers.
type TableSchema interface {
	tableBinder
}

// Their own names keep the binders' types out of the documentation.
type (
	formBinder  = bind.FormBinder
	tableBinder = bind.TableBinder
)

// Policy is what the users of type U may do with the records of a model M:
// an ability for each of a resource's operations, as the application's
// policies write them. A resource refuses to boot with a policy that leaves
// out ViewAny, Create, Update or Delete, so that no operation is open by
// omission; one that its users may all do takes an ability that returns
// nil. View may be left out: the users view the records they may update.
// Reorder decides who puts the records of a reorderable table in order, and
// such a table refuses to boot without it.
type Policy[M any, U auth.Authenticatable] struct {
	// Owner names the policy's abilities, Owner::view_any and the rest, as
	// a roles plugin grants them: PostPolicy unless set, the model's type
	// name followed by Policy. It is an ASCII letter, then ASCII letters,
	// digits and underscores, such as MediaPolicy for a model MediaFile.
	Owner string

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
	// Replicate can further restrict a copy of a record, which needs View and
	// Create.
	Replicate func(record *M) auth.Ability[U]
	// ViewActivity can further restrict a record's timeline and its entries
	// on the Activity page.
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
	// RevokeAIAccess decides, on the resource of the panel's users, who sees
	// another user's access tokens and connected AI clients on their View
	// page and revokes them, nobody unless set.
	RevokeAIAccess func(record *M) auth.Ability[U]
}

// Resource is a model's pages in a panel: its list, its View page, and its
// create and edit pages, for the users of type U. Its slug and labels derive
// from the model's name by the contract's naming rule, "products" and
// "product" for Product, unless it sets its own.
//
// Go infers neither type parameter from the resource's setters, so a
// resource names both:
//
//	panels.NewResource[models.Product]()
type Resource[M any, U auth.Authenticatable] struct {
	resourceMember
	engine *resource
}

func resourceShell[M any, U auth.Authenticatable](engine *resource) *Resource[M, U] {
	return &Resource[M, U]{resourceMemberOf(engine), engine}
}

// A record crosses it as an any that holds the model's *M.
type resource struct {
	site  callsite.Site
	model rows.Model
	users users.Users

	trash               trash
	withoutActivityLog  bool
	restorable          bool
	discussions         bool
	search              globalSearch
	labels              Labels
	policy              resourcePolicy
	form                func(probe *bind.Probe) (bind.Form, error)
	infolist            func(probe *bind.Probe) (bind.Infolist, error)
	navigation          resourceNavigation
	widgets             resourceWidgets
	parentBadge         func(context.Context, any) (*schema.NavigationBadge, error)
	parentType          reflect.Type
	badge               func(ctx context.Context) (*schema.NavigationBadge, error)
	table               func(probe *bind.Probe, title string) (bind.Table, error)
	narrowed            bind.Narrowed
	owner               func(probe *bind.Probe) (tenantOwner, error)
	shared              bool
	subscription        *bool
	simple              bool
	wholeRecords        bool
	version             func(probe *bind.Probe) (bind.Field, error)
	withoutVersionCheck bool
	withoutTransactions bool
	title               func(probe *bind.Probe) (bind.Field, error)
	exporter            func(probe *bind.Probe) (bind.Exporter, error)
	importer            func(probe *bind.Probe) (bind.Importer, error)
	accesses            [bind.Interfaces]func(probe *bind.Probe) (bind.Exposure, error)
	withoutPages        withoutPages
	rules               []columnRules
	// The pointer to a new extra input of the form, whose fields no column holds.
	newExtra        func() any
	formLocked      func(ctx context.Context, record any) (string, error)
	lifecycle       resourceLifecycle
	actions         placedActions
	managers        []registeredManager
	combineManagers bool
	lenses          []*lens
	// Set on the resource as one of its lenses lists it.
	lens  *lens
	pages pageSettings
	// Set on a relation manager's resource bound to an owner.
	relation                 *relationBinding
	managed                  bool
	activitySource           *resource
	in                       *Cluster
	nested                   *nesting
	subNavigation            *subNavigation
	records                  records
	titleFunc                func(ctx context.Context, record any) string
	pluralSet, navigationSet bool

	// The resource that Clone copied, nil on one that is no copy.
	source *resource

	resolved resolution
}

// What a resource's boot resolves of what its host declared, which only the
// boot and the panel's checks after it write.
type resolution struct {
	booted bool
	// The resource that booted, which its copies under a parent's record keep, or the one that a relation manager lists.
	self         *resource
	bootErr      error
	keyColumn    string
	routeKey     string
	declared     schema.Resource
	revision     string
	inputs       []bind.Input
	adjustments  []bind.Adjustment
	disabledWhen *schema.Expr
	saveButtons  []bind.SaveButton
	stepHooks    []bind.StepHook
	list         bind.Table
	indexColumns []string
	titleColumn  string
	columnRules  map[string][]rulesFunc
	ownerField   *bind.Field
	ownedBy      *tenantOwner
	parentKeys   func(key any) *db.Query
	ownerParent  *resource
	versionField *bind.Field
	updatedAt    *bind.Field
	actions      boundActions
	entries      resourceEntries
	exposures    [bind.Interfaces]bind.Exposure
	export       *bind.Exporter
	imports      *bind.Importer
	lensLists    []*resource
	// lensOf is the resource that a lens lists, whose own list has none.
	lensOf *resource
}

// What a resource's writes run besides its own: the hooks around them and the
// writes that replace the model's.
type resourceLifecycle struct {
	createRecord       func(ctx context.Context, record any) (any, error)
	replacedSave       func(ctx context.Context, record any, values db.Values) error
	replacedDelete     func(ctx context.Context, record any) error
	mutateBeforeFill   dataHook
	mutateBeforeCreate dataHook
	mutateBeforeSave   dataHook
	beforeCreate       func(ctx context.Context) error
	afterCreate        func(ctx context.Context, record any) error
	beforeSave         func(ctx context.Context, record any) error
	afterSave          func(ctx context.Context, record any) error
	beforeDelete       func(ctx context.Context, record any) error
	afterDelete        func(ctx context.Context, record any) error
	reorderHooks       reorderHooks
}

// Which of a resource's pages it has, how they are worded and laid out, and
// what a create and a save show and lead to.
type pageSettings struct {
	withoutCreate            bool
	withoutView              bool
	withoutEdit              bool
	heading                  func(ctx context.Context, page RecordLessPage) (schema.PageHeading, error)
	recordHeading            func(ctx context.Context, operation schema.Operation, record any) (schema.PageHeading, error)
	maxContentWidth          schema.Width
	withoutStickyFormActions bool
	withoutRecordNavigation  bool
	autosave                 *time.Duration
	createRedirect           func(record any) RedirectPage
	editRedirect             func(record any) RedirectPage
	createdNotification      func(ctx context.Context, record any) (*Notification, error)
	savedNotification        func(ctx context.Context, record any) (*Notification, error)
}

type columnRules struct {
	field func(probe *bind.Probe) (bind.Field, error)
	rules rulesFunc
}

// The record is nil on a create.
type rulesFunc func(ctx context.Context, record any) ([]validation.Rule, error)

// NewResource returns the resource of the model M for the users of type U.
func (Typed[U]) NewResource[M any]() *Resource[M, U] {
	return resourceShell[M, U](&resource{
		site: callsite.Here(), model: rows.ModelOf[M](), users: users.Of[U](), labels: labelsOf(bind.TypeName(reflect.TypeFor[M]())), records: tableRecords{},
	})
}

// Slug sets the segment of the resource's URLs, in kebab case, such as
// catalog-products.
func (r *Resource[M, U]) Slug(slug string) *Resource[M, U] {
	r.engine.labels.Slug = slug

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
// stays its own. The panel's global search finds the records once, under the
// registration that comes first.
func (r *Resource[M, U]) Clone() *Resource[M, U] {
	clone := *r.engine
	clone.site, clone.source = callsite.Here(), r.engine.registered()
	clone.resolved = resolution{}
	clone.managers = slices.Clip(clone.managers)
	clone.rules = slices.Clip(clone.rules)

	return resourceShell[M, U](&clone)
}

// The same for a resource and its clones.
func (r *resource) registered() *resource { return cmp.Or(r.source, r) }

// WithoutCreatePage keeps the resource from creating records: its list
// offers no create, and its create page and its store answer a 404.
func (r *Resource[M, U]) WithoutCreatePage() *Resource[M, U] {
	r.engine.pages.withoutCreate = true

	return r
}

// WithoutViewPage leaves out the records' View page: its route answers a
// 404, and the list and the edit page link to no View page. The policy's
// View still decides who reads a record: its other pages, its nested
// resources and its private files.
func (r *Resource[M, U]) WithoutViewPage() *Resource[M, U] {
	r.engine.pages.withoutView = true

	return r
}

// WithoutEditPage leaves out the records' edit page, such as a store's that
// keeps files it can't change: its route and its save answer a 404, the
// list and the View page offer no Edit action, the list's rows lead to the
// View page, a create goes to the View page or the list, and EditURL fails.
// A resource that lists EditAction fails to boot.
func (r *Resource[M, U]) WithoutEditPage() *Resource[M, U] {
	r.engine.pages.withoutEdit = true

	return r
}

func (r *resource) hasEditPage() bool {
	return !r.pages.withoutEdit
}

// ModelLabel sets the name of one record, such as "product". The plural and
// the navigation label follow from it, unless set.
func (r *Resource[M, U]) ModelLabel[T i18n.Words](label T) *Resource[M, U] {
	r.engine.labels.ModelLabel, r.engine.labels.given.model = messages.WordsOf(label)
	r.engine.labels = r.engine.labels.withDerived(r.engine.pluralSet, r.engine.navigationSet)

	return r
}

// PluralModelLabel sets the name of several records, such as "products". The
// navigation label follows from it, unless set.
func (r *Resource[M, U]) PluralModelLabel[T i18n.Words](label T) *Resource[M, U] {
	r.engine.labels.PluralModelLabel, r.engine.labels.given.plural = messages.WordsOf(label)
	r.engine.pluralSet = true
	r.engine.labels = r.engine.labels.withDerived(true, r.engine.navigationSet)

	return r
}

// NavigationLabel sets the label of the resource's item in the panel's
// navigation, such as "Products".
func (r *Resource[M, U]) NavigationLabel[T i18n.Words](label T) *Resource[M, U] {
	r.engine.labels.NavigationLabel, r.engine.labels.given.navigation = messages.WordsOf(label)
	r.engine.navigationSet = true

	return r
}

// Policy sets what the panel's users may do with the resource's records.
func (r *Resource[M, U]) Policy(policy Policy[M, U]) *Resource[M, U] {
	r.engine.policy = policyOf(policy)

	return r
}

// Scope keeps every read and write of the resource's records to those that
// scope keeps, such as the posts of one kind:
//
//	resource.Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
//		return query.WhereNull("imported_at")
//	})
//
// A record outside it is a 404, as if it didn't exist. Give what depends on
// the request or its user to QueryFunc, which narrows the records further.
func (r *Resource[M, U]) Scope(scope func(query *model.Builder[M]) *model.Builder[M]) *Resource[M, U] {
	r.engine.narrowed.Scope = bind.ScopeOf(scope)

	return r
}

// QueryFunc keeps every read and write of the resource's records to the
// query that narrow returns from the resource's query for the request on
// ctx and its user, such as the posts that a writer wrote:
//
//	resource.QueryFunc(func(ctx context.Context, query *model.Builder[models.Post], user *models.User) (*model.Builder[models.Post], error) {
//		return query.WhereEq("author_id", user.ID), nil
//	})
//
// A record outside it is a 404, as if it didn't exist, and an error fails
// the read or the write.
func (r *Resource[M, U]) QueryFunc(narrow func(ctx context.Context, query *model.Builder[M], user *U) (*model.Builder[M], error)) *Resource[M, U] {
	r.engine.narrowed.Query = bind.QueryOfAnyone(narrow)

	return r
}

// Simple makes the resource create and edit its records in its list's
// modal, as Filament's simple resources do, with no create or edit page:
// a write goes back to the list.
func (r *Resource[M, U]) Simple() *Resource[M, U] {
	r.engine.simple = true

	return r
}

// Version names the integer column that holds each record's version, which
// every save increments, by a pointer into p, a probe of the model, and which
// no field of the form may write. A save names the version that its page
// showed in If-Match. One that names an older version than the record's
// writes nothing, and the form merges the other save's values. One that names
// none is a 428. Without Version, a record's version is its updated_at, when
// the model has one, or else a hash of the edit page's fields, which misses a
// change to a column that the form doesn't show.
func (r *Resource[M, U]) Version[V ~int | ~int32 | ~int64](field func(p *M) *V) *Resource[M, U] {
	r.engine.version = resolvedOver(func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) })

	return r
}

// WithoutVersionCheck lets a save write over a record whatever its version,
// which the resource's pages don't show.
func (r *Resource[M, U]) WithoutVersionCheck() *Resource[M, U] {
	r.engine.withoutVersionCheck = true

	return r
}

// WithoutDatabaseTransactions runs the resource's creates, saves and
// deletes outside the transaction that the panel's DatabaseTransactions
// wraps them in, such as a create whose AfterCreate sends mail that mustn't
// wait for a commit. A write that needs a transaction of its own still runs
// in one: a save that names its record's version, a create or a save that
// links records through a belongs-to-many field, and a save of a form that
// FormLockedFunc locks or whose tree select leaves the record out.
func (r *Resource[M, U]) WithoutDatabaseTransactions() *Resource[M, U] {
	r.engine.withoutTransactions = true

	return r
}

// CreateRecordFunc creates the record of the create page through write in
// place of the model's insert, such as a record that a service creates.
// write receives the record that the form's valid values fill, as
// MutateBeforeCreate changes them, with the tenant's key set, between the
// create hooks and in the create's transaction, and returns the record it
// created, which the page goes to. The form may leave out a column that the
// model requires, which write then sets.
func (r *Resource[M, U]) CreateRecordFunc(write func(ctx context.Context, record *M) (*M, error)) *Resource[M, U] {
	r.engine.lifecycle.createRecord = nil
	if write != nil {
		r.engine.lifecycle.createRecord = func(ctx context.Context, record any) (any, error) {
			created, err := write(ctx, rows.As[M](record))

			return rows.Held(created), err
		}
	}

	return r
}

// SaveRecordFunc saves the record through write in place of the model's
// update, wherever the resource's form saves one: the edit page, a simple
// resource's modal, an editable cell and an import's rows. write receives
// the record as it is stored and the columns that the form writes, by name,
// as model.Update takes them and as MutateBeforeSave changes them, between
// the save hooks and in the save's transaction. It saves them and reads
// them back into record, such as through a service:
//
//	resource.SaveRecordFunc(func(ctx context.Context, order *models.Order, values db.Values) error {
//		return fulfilment.Amend(ctx, order, values)
//	})
//
// The save still advances the resource's Version column when write doesn't,
// and fails with a 403 when write leaves the record to another tenant.
func (r *Resource[M, U]) SaveRecordFunc(write func(ctx context.Context, record *M, values db.Values) error) *Resource[M, U] {
	r.engine.lifecycle.replacedSave = nil
	if write != nil {
		r.engine.lifecycle.replacedSave = func(ctx context.Context, record any, values db.Values) error {
			return write(ctx, rows.As[M](record), values)
		}
	}

	return r
}

// DeleteRecordFunc deletes the record through write in place of the
// model's delete, wherever the resource deletes one: its pages, its rows
// and its bulk Delete, and the Delete of a relation manager over its
// records, unless the manager has its own. write runs between BeforeDelete
// and AfterDelete, in the delete's transaction, and decides whether the row
// goes, stays or moves to the trash:
//
//	resource.DeleteRecordFunc(func(ctx context.Context, customer *models.Customer) error {
//		return model.Update(ctx, customer, db.Values{"name": "Erased customer", "phone": nil})
//	})
func (r *Resource[M, U]) DeleteRecordFunc(write func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.replacedDelete = hookOver(write)

	return r
}

func (r *resource) databaseTransactions(panel bool) bool {
	return r.records.inDatabase() && panel && !r.withoutTransactions
}

// RecordTitleAttribute names the column that names each record in titles
// and messages, such as a post's headline on its edit page, by a pointer
// into p, a probe of the model, such as
// func(p *models.Post) *string { return &p.Title }. The list and the record
// pages send the column with each record, and a record's card shows it as
// its title.
func (r *Resource[M, U]) RecordTitleAttribute[V any](field func(p *M) *V) *Resource[M, U] {
	r.engine.title = resolvedOver(func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) })

	return r
}

// RecordTitleFunc words each record's title from what it holds and the
// request on ctx, such as its locale, for a resource whose title isn't one
// attribute, such as a comment's "Comment by Ada on Rust 2027", in place of
// its RecordTitleAttribute: the title of its
// edit and View pages, its breadcrumbs and browser tab, the confirmations
// and toasts that name it, and its global search results. The list and the
// record pages send it with each record. A relation manager's records keep
// their own resource's titles.
func (r *Resource[M, U]) RecordTitleFunc(title func(ctx context.Context, record *M) string) *Resource[M, U] {
	r.engine.titleFunc = valueIn(title)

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
	r.engine.rules = append(r.engine.rules, columnRules{
		field: resolvedOver(func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) }),
		rules: readOver(rules),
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
	r.engine.formLocked = readOver(locked)

	return r
}

func (r *resource) formLockReason(ctx context.Context, record any) (string, error) {
	if r.formLocked == nil {
		return "", nil
	}

	return r.formLocked(ctx, record)
}

// MutateBeforeFill sets the hook that changes the values that the edit and
// View pages start record's form with, through data, a copy of the record,
// such as a value that the page shows in another unit than the column
// stores. The record's version stays the stored record's, and a field that
// the user may not see stays out of the page.
func (r *Resource[M, U]) MutateBeforeFill(hook func(ctx context.Context, data *form.FormData[M], record *M) error) *Resource[M, U] {
	r.engine.lifecycle.mutateBeforeFill = dataHookOver(hook)

	return r
}

// MutateBeforeCreate sets the hook that changes the values that a create
// writes, through data, once the form is valid and before BeforeCreate. An
// error halts the create.
func (r *Resource[M, U]) MutateBeforeCreate(hook func(ctx context.Context, data *form.FormData[M]) error) *Resource[M, U] {
	r.engine.lifecycle.mutateBeforeCreate = nil
	if hook != nil {
		r.engine.lifecycle.mutateBeforeCreate = dataHookOver(func(ctx context.Context, data *form.FormData[M], _ *M) error { return hook(ctx, data) })
	}

	return r
}

// MutateBeforeSave sets the hook that changes the values that a save writes
// to record, through data, once the form is valid and before BeforeSave. An
// error halts the save.
func (r *Resource[M, U]) MutateBeforeSave(hook func(ctx context.Context, data *form.FormData[M], record *M) error) *Resource[M, U] {
	r.engine.lifecycle.mutateBeforeSave = dataHookOver(hook)

	return r
}

// BeforeCreate sets the hook that runs before the resource creates a
// record, once its form is valid. An error halts the create.
func (r *Resource[M, U]) BeforeCreate(hook func(ctx context.Context) error) *Resource[M, U] {
	r.engine.lifecycle.beforeCreate = hook

	return r
}

// AfterCreate sets the hook that runs once the resource created record. An
// error halts the request, and rolls the create back in a panel with
// database transactions, or when the form links records through a
// belongs-to-many field.
func (r *Resource[M, U]) AfterCreate(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.afterCreate = hookOver(hook)

	return r
}

// BeforeSave sets the hook that runs before the resource saves record, once
// its form is valid, with the record as it is stored. An error halts the
// save.
func (r *Resource[M, U]) BeforeSave(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.beforeSave = hookOver(hook)

	return r
}

// AfterSave sets the hook that runs once the resource saved record. An
// error halts the request, and rolls the save back in a panel with database
// transactions, or when the save names the record's version or the form
// links records through a belongs-to-many field.
func (r *Resource[M, U]) AfterSave(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.afterSave = hookOver(hook)

	return r
}

// BeforeDelete sets the hook that runs before the resource deletes record.
// An error halts the delete.
func (r *Resource[M, U]) BeforeDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.beforeDelete = hookOver(hook)

	return r
}

// AfterDelete sets the hook that runs once the resource deleted record, with
// the record as it was. An error halts the request, and rolls the delete
// back in a panel with database transactions.
func (r *Resource[M, U]) AfterDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.engine.lifecycle.afterDelete = hookOver(hook)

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
// ResourceCreatePageRedirect. "Create and add another" still returns to the
// create page.
func (r *Resource[M, U]) CreatePageRedirectFunc(redirect func(record *M) RedirectPage) *Resource[M, U] {
	r.engine.pages.createRedirect = valueOver(redirect)

	return r
}

// EditPageRedirectFunc sends the edit page, once it saves a record, to the
// page that redirect gives for the record, in place of the panel's
// ResourceEditPageRedirect. A section's save stays on the edit page.
func (r *Resource[M, U]) EditPageRedirectFunc(redirect func(record *M) RedirectPage) *Resource[M, U] {
	r.engine.pages.editRedirect = valueOver(redirect)

	return r
}

// CreatedNotificationFunc replaces the toast of a create with the one that
// notification gives for the created record, none when it returns nil.
// Without it, the toast names the model, with the record's title and a link
// to its View page. An error fails the request once the record is created.
func (r *Resource[M, U]) CreatedNotificationFunc(notification func(ctx context.Context, record *M) (*Notification, error)) *Resource[M, U] {
	r.engine.pages.createdNotification = readOver(notification)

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
	r.engine.pages.savedNotification = readOver(notification)

	return r
}

// MaxContentWidth sets how wide the content of the resource's pages is at
// most, in place of the panel's.
func (r *Resource[M, U]) MaxContentWidth(width schema.Width) *Resource[M, U] {
	r.engine.pages.maxContentWidth = width

	return r
}

// WithoutStickyFormActions leaves the form's buttons at the end of the
// create and edit pages, rather than in a bar at the bottom of the window
// that says whether the form has unsaved changes.
func (r *Resource[M, U]) WithoutStickyFormActions() *Resource[M, U] {
	r.engine.pages.withoutStickyFormActions = true

	return r
}

// WithoutRecordNavigation leaves Previous and Next out of the View and edit
// pages, which otherwise lead through the records of the list that the user
// came from, in its search, filters, tab and sort.
func (r *Resource[M, U]) WithoutRecordNavigation() *Resource[M, U] {
	r.engine.pages.withoutRecordNavigation = true

	return r
}

// Autosave saves the edit page's form on its own once the user stops
// changing it for delay, as in Autosave(5 * time.Second), under the policy,
// the rules, the hooks and the version check of a save by hand, with no
// toast. A create still waits for the user to submit it.
func (r *Resource[M, U]) Autosave(delay time.Duration) *Resource[M, U] {
	r.engine.pages.autosave = &delay

	return r
}

func (r *resource) savedToast(ctx context.Context, record any, created bool) (*Notification, bool, error) {
	hook := r.pages.savedNotification
	if created {
		hook = r.pages.createdNotification
	}
	if hook == nil {
		return nil, false, nil
	}
	toast, err := hook(ctx, record)

	return toast, true, err
}

func (r *resource) savedPage(record any, created bool) (RedirectPage, bool) {
	hook := r.pages.editRedirect
	if created {
		hook = r.pages.createRedirect
	}
	if hook == nil {
		return RedirectPageEdit, false
	}

	return hook(record), true
}

func (r *resource) recordTitle(ctx context.Context, record any) (string, error) {
	if r.titleFunc != nil {
		return r.titleFunc(ctx, record), nil
	}

	return r.columnTitle(ctx, record)
}

func (r *resource) columnTitle(ctx context.Context, record any) (string, error) {
	if r.resolved.titleColumn == "" {
		return "", nil
	}
	value, err := wire.NewWriter().Attribute(record, r.resolved.titleColumn)
	if err != nil {
		return "", err
	}
	if value.Kind() == '{' {
		if driver, locale := r.titleTranslations(ctx); driver != nil {
			return r.translatedTitle(ctx, driver, record, locale)
		}
	}
	var title string
	if json.Unmarshal(value, &title) == nil {
		return title, nil
	}
	if string(value) == "null" {
		return "", nil
	}

	return string(value), nil
}

// The defaults, by column, of the create page whose URL fills it with fill.
func (r *resource) filledWith(ctx context.Context, fill map[string]any) (map[string]jsontext.Value, error) {
	if len(fill) == 0 {
		return nil, nil
	}
	access, err := r.fieldAccess(ctx)
	if err != nil {
		return nil, err
	}
	values := map[string]jsontext.Value{}
	for _, input := range r.resolved.inputs {
		column := input.Field.Column
		value, ok := fill[column]
		if !ok || input.Field.Extra || !input.Writes(schema.OperationCreate) || input.FillOnCreate != nil || access.IsLocked(column) || editsRelated(input) {
			continue
		}
		if decoded, ok := fillValue(input.WireType(), value); ok {
			values[column] = decoded
		}
	}

	return values, nil
}

func fillValue(t reflect.Type, value any) (jsontext.Value, bool) {
	var raw jsontext.Value
	switch value := value.(type) {
	case string:
		raw = bind.TextJSON(t, value)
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
			items[i] = bind.TextJSON(list.Elem(), item)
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

// IndexURL returns the URL of the resource's list in the panel of the
// request on ctx, under its tenant.
func (r *Resource[M, U]) IndexURL(ctx context.Context) (string, error) {
	return pageURL(ctx, r.engine, "index", "")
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
	location, err := pageURL(ctx, r.engine, "create", "")
	if err != nil {
		return "", err
	}

	return r.engine.filled(location, fillOver(fill))
}

func (r *resource) filled(location string, fill func(record any, values *bind.FormValues)) (string, error) {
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
	return r.engine.editURL(ctx, record)
}

func (r *resource) editURL(ctx context.Context, record any) (string, error) {
	if r.pages.withoutEdit {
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
	return r.engine.viewURL(ctx, record)
}

func (r *resource) viewURL(ctx context.Context, record any) (string, error) {
	key, err := r.bootedKey(record)
	if err != nil {
		return "", err
	}

	return pageURL(ctx, r, "show", key)
}

func (r *resource) fillQuery(fill func(record any, values *bind.FormValues)) (url.Values, error) {
	record := r.model.New()
	values := &bind.FormValues{Field: func(column string) (bind.Input, bool) {
		input, ok := r.input(column, schema.OperationCreate)
		return input, ok && input.Writes(schema.OperationCreate) && input.FillOnCreate == nil
	}}
	fill(record, values)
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
	r.engine.newExtra = nil
	r.engine.form = resolvedOver(func(probe *bind.Probe, p *M) (bind.Form, error) {
		probe.AllowStepHooks()
		probe.AllowChildren()
		probe.AllowRelated()
		probe.AllowSaveButtons()
		return build(p).BindForm(probe)
	})

	return r
}

// Table sets the resource's list, which build returns over p, a probe of the
// model whose fields its columns point to:
//
//	resource.Table(func(p *models.Product) *table.Table {
//		return table.New(table.NewTextColumn(&p.Name).Searchable().Sortable())
//	})
func (r *Resource[M, U]) Table[T TableSchema](build func(p *M) T) *Resource[M, U] {
	r.engine.table = tableOver(build)

	return r
}

func tableOver[M any, T TableSchema](build func(p *M) T) func(probe *bind.Probe, title string) (bind.Table, error) {
	return func(probe *bind.Probe, title string) (bind.Table, error) {
		return bind.Declared(func() (bind.Table, error) { return build(rows.As[M](probe.Value())).BindTable(probe, title) })
	}
}

func (r *resource) boot() error {
	if r.resolved.booted {
		return r.resolved.bootErr
	}
	declared := *r
	r.resolved.booted, r.resolved.self = true, cmp.Or(r.resolved.self, r)
	problems := r.bootProblems()
	// The problems may hold nil, of the checks that found none.
	if errors.Join(problems...) == nil {
		problems = r.bootLenses(declared)
	}
	r.resolved.bootErr = r.site.At(errors.Join(problems...))

	return r.resolved.bootErr
}

func (r *resource) bootProblems() []error {
	modelType := r.model.Type()
	if !r.isStored() {
		key, err := bind.KeyColumn(modelType)
		if err != nil {
			return []error{err}
		}
		r.resolved.keyColumn, r.resolved.routeKey = key, key
		if named, ok := r.model.New().(routeKeyNamer); ok {
			r.resolved.routeKey = named.RouteKeyName()
		}
	}
	var err error

	problems := r.policyProblems()
	if err := r.narrowed.Problem("its"); err != nil {
		problems = append(problems, err)
	}
	probe := bind.ProbeOfNew(r.model.New())
	if store := r.stored(); store != nil {
		key, err := store.key(probe)
		if err != nil {
			return append(problems, callsite.Within("its store's key", err))
		}
		r.resolved.keyColumn, r.resolved.routeKey = key.Column, key.Column
	}
	if r.title != nil {
		field, err := r.title(probe)
		if err != nil {
			problems = append(problems, callsite.Within("its record title attribute", err))
		} else {
			r.resolved.titleColumn = field.Column
		}
	}
	var form bind.Form
	if r.form != nil {
		if form, err = r.form(probe); err != nil {
			problems = append(problems, callsite.Within("its form", err))
		}
		problems = append(problems, extraProblems(modelType, form.Inputs)...)
	}
	var table bind.Table
	tableBound := false
	problems = append(problems, r.pagelessProblems()...)
	if r.table == nil {
		if r.managed || r.lens != nil {
			problems = append(problems, fmt.Errorf("it has no table: give it one with Table"))
		}
		// A resource without pages lists its records in their default order and pages, with no column to search or
		// sort by.
		if table, err = emptyTable(probe, r.resolved.titleColumn); err != nil {
			problems = append(problems, err)
		} else {
			tableBound = !r.hasPages()
		}
	} else if table, err = r.table(probe, r.resolved.titleColumn); err != nil {
		problems = append(problems, callsite.Within("its table", err))
	} else {
		tableBound = true
	}
	if table.Labels != nil {
		if r.managed {
			// A manager has no navigation of its own to label.
			r.labels, r.pluralSet, r.navigationSet = r.labels.over(*table.Labels), true, true
		} else {
			problems = append(problems, errors.New("its table's ModelLabel and PluralModelLabel name a relation manager's records: name the resource's with its own ModelLabel and PluralModelLabel"))
		}
	}
	r.resolved.columnRules = map[string][]rulesFunc{}
	for _, extra := range r.rules {
		field, err := extra.field(probe)
		if err != nil {
			problems = append(problems, callsite.Within("its RulesFunc", err))
			continue
		}
		switch {
		case !r.hasPages() && !r.inputTakes(field.Column):
			problems = append(problems, fmt.Errorf("its RulesFunc checks the %s column, which no member of its Input takes: add the member, or remove the rules", field.Column))
			continue
		case r.hasPages() && !slices.ContainsFunc(form.Inputs, func(input bind.Input) bool { return input.Field.Column == field.Column }):
			problems = append(problems, fmt.Errorf("its RulesFunc checks the %s column, which no field of its form writes: add a field of the column to the form, or remove the rules", field.Column))
			continue
		}
		r.resolved.columnRules[field.Column] = append(r.resolved.columnRules[field.Column], extra.rules)
	}
	// A relation manager's is its related resource's, whose cluster's path it holds already.
	if !r.managed && !names.IsKebab(r.labels.Slug) {
		problems = append(problems, fmt.Errorf("its slug %q isn't in kebab case: set one with Slug, such as %q", r.labels.Slug, names.Kebab(r.labels.Slug)))
	}
	if r.in != nil {
		r.labels.Slug = r.in.path(r.labels.Slug)
	}
	problems = append(problems, r.nestedProblems(probe)...)
	problems = append(problems, r.subNavigationProblems()...)
	if r.version != nil && r.withoutVersionCheck {
		problems = append(problems, errors.New("its Version names the column that versions the records, which WithoutVersionCheck doesn't check: remove one of them"))
	}
	if r.version != nil {
		field, err := r.version(probe)
		if err != nil {
			problems = append(problems, callsite.Within("its version's column", err))
		} else {
			r.resolved.versionField = &field
		}
	}
	for _, field := range db.Fields(modelType) {
		if field.Column == "updated_at" {
			r.resolved.updatedAt = &bind.Field{Column: field.Column, Index: field.Index}
		}
	}
	problems = append(problems, narrowingProblems(form.Inputs, r.users.Type())...)
	for _, input := range form.Inputs {
		if counter := r.resolved.versionField; counter != nil && input.Field.Column == counter.Column && (input.Writes(schema.OperationCreate) || input.Writes(schema.OperationEdit)) {
			problems = append(problems, input.Site.At(fmt.Errorf("its form has a field for %s, the column that its Version names, which each save counts up: remove the field", counter.Column)))
		}
		if input.UniqueWhere != nil && input.UniqueIn != modelType {
			problems = append(problems, input.Site.At(fmt.Errorf("its %s field's UniqueWhere narrows a query of another model than %s: write it over *model.Builder[%s]", input.Field.Column, modelType.Name(), modelType.Name())))
		}
	}

	problems = append(problems, r.callbackProblems(table)...)
	if !r.managed {
		for _, column := range table.JoinRows {
			problems = append(problems, fmt.Errorf("its table shows the %s column of the join row %s, which only a relation manager's table reads, for the join row that links each record to its owner: show it there", column.Field.Column, column.Row.Name()))
		}
	}
	r.resolved.inputs, r.resolved.list = form.Inputs, table
	problems = append(problems, r.relatedProblems()...)
	problems = append(problems, r.bootOwnership(probe)...)
	problems = append(problems, r.editableProblems()...)
	if table.Reorder != nil && r.policy.reorder == nil {
		problems = append(problems, fmt.Errorf("its table is reorderable, which its policy's Reorder decides who may do: set Reorder to the application's ability"))
	}
	if tree := table.Tree; tree != nil && table.Reorder != nil && !slices.ContainsFunc(r.resolved.inputs, func(input bind.Input) bool {
		return input.Field.Column == tree.Parent.Column && input.Tree != nil && input.Writes(schema.OperationEdit)
	}) {
		problems = append(problems, fmt.Errorf("its table's Tree writes %s through the form's field of the same column, which the form must have and its edit page write: add a TreeSelect with IgnoreRecord, or drop Reorderable for a tree to read", tree.Parent.Column))
	}
	if tableBound && table.Reorder == nil && (r.lifecycle.reorderHooks.before != nil || r.lifecycle.reorderHooks.after != nil) {
		problems = append(problems, fmt.Errorf("it has a reorder hook, but its table isn't reorderable: make it Reorderable, or drop BeforeReorder and AfterReorder"))
	}
	r.resolved.adjustments, r.resolved.disabledWhen, r.resolved.stepHooks = form.Adjustments, form.DisabledWhen, form.StepHooks
	r.resolved.saveButtons = form.SaveButtons
	// The default sort's columns are the table's to sort by, as its sortable
	// columns are.
	defaultSort := table.Schema.DefaultSortThen
	if table.Schema.DefaultSort != nil {
		defaultSort = append([]schema.DefaultSort{*table.Schema.DefaultSort}, defaultSort...)
	}
	for _, level := range defaultSort {
		if !slices.Contains(r.resolved.list.Sortable, level.Column) {
			r.resolved.list.Sortable = append(r.resolved.list.Sortable, level.Column)
		}
	}
	r.resolved.declared = schema.Resource{
		Slug:               r.labels.Slug,
		ModelLabel:         r.labels.ModelLabel,
		PluralModelLabel:   r.labels.PluralModelLabel,
		NavigationLabel:    r.labels.NavigationLabel,
		RecordRouteKeyName: r.resolved.routeKey,
		Form:               form.Schema,
		Table:              table.Schema,
		MaxContentWidth:    r.pages.maxContentWidth,
	}
	if r.lens != nil {
		r.resolved.declared.Lens = r.lens.name
	}
	if !r.pages.withoutStickyFormActions {
		r.resolved.declared.FormActionsAreSticky = new(true)
	}
	if !r.hasRecordNavigation() {
		r.resolved.declared.WithoutRecordNavigation = new(true)
	}
	if r.pages.autosave != nil {
		if *r.pages.autosave < 0 {
			problems = append(problems, fmt.Errorf("its autosave delay %s is negative: give the edit page a pause to wait for, such as 5 * time.Second", *r.pages.autosave))
		}
		r.resolved.declared.Autosave = new(r.pages.autosave.Milliseconds())
	}
	if r.resolved.titleColumn != "" {
		r.resolved.declared.RecordTitleAttribute = new(r.resolved.titleColumn)
	}
	r.resolved.indexColumns = indexColumns(r.resolved.routeKey, r.resolved.titleColumn, table.Schema)
	problems = append(problems, r.bootSearch(probe)...)
	problems = append(problems, r.bootTransfers(probe, form)...)
	problems = append(problems, r.bootActions(probe, form)...)
	problems = append(problems, r.bootTrash(probe)...)
	problems = append(problems, r.bootWidgets()...)
	problems = append(problems, r.bootEntries(probe, form.Entries)...)
	problems = append(problems, r.managerProblems()...)
	problems = append(problems, r.bootExposures(probe)...)
	problems = append(problems, r.discussionFieldProblems()...)
	problems = append(problems, r.activityProblems()...)
	if r.isStored() {
		problems = append(problems, r.bootStore(table)...)
	}
	if len(problems) > 0 {
		return problems
	}
	if r.resolved.revision, err = r.declaration().revision(); err != nil {
		return []error{fmt.Errorf("its schema doesn't encode as JSON: %w", err)}
	}

	return nil
}

// As Laravel Go's model.RouteKey reads it.
type routeKeyNamer interface {
	RouteKeyName() string
}

// A policy without an ability that the pages need would let everyone whom the panel lets in do it.
func (r *resource) policyProblems() []error {
	abilities := []policyNeed{{"ViewAny", r.policy.viewAny == nil && r.policy.guestViewAny == nil}}
	if !r.isStored() {
		abilities = append(abilities,
			policyNeed{"Create", r.policy.create == nil},
			policyNeed{"Update", r.policy.update == nil},
			policyNeed{"Delete", r.policy.delete == nil},
		)
	}

	problems := r.missingAbilities(abilities...)
	if _, err := names.Ability(r.policyOwner(), "view_any"); err != nil {
		problems = append(problems, fmt.Errorf("its policy's Owner %q names no ability, since %w: give it an ASCII letter, then ASCII letters, digits and underscores, such as PostPolicy", r.policy.owner, err))
	}

	return problems
}

type policyNeed struct {
	name    string
	missing bool
}

func (r *resource) missingAbilities(abilities ...policyNeed) []error {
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

func indexColumns(routeKey, title string, table schema.Table) []string {
	columns := []string{routeKey}
	if table.Board != nil {
		columns = append(columns, table.Board.Column)
	}
	if calendar := table.Calendar; calendar != nil {
		for _, column := range []string{calendar.Start, calendar.End, calendar.Title} {
			if column != "" && !slices.Contains(columns, column) {
				columns = append(columns, column)
			}
		}
	}
	if planner := table.Planner; planner != nil {
		for _, column := range []string{planner.Start, planner.End, planner.Row, planner.Title} {
			if column != "" && !slices.Contains(columns, column) {
				columns = append(columns, column)
			}
		}
	}
	if title != "" && !slices.Contains(columns, title) {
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

func (r *resource) callbackProblems(table bind.Table) []error {
	var problems []error
	model, user := r.model.Type(), r.users.Type()
	for _, filter := range table.Filters {
		if filter.WithoutQuery {
			problems = append(problems, filter.Site.At(fmt.Errorf("its table's %s filter applies a query that it has none of: give it one with Scope or QueryFunc", filter.Name)))
		}
		for _, callback := range filter.Callbacks {
			problems = append(problems, filter.Site.At(callback.Check("its table's "+filter.Name+" filter", model, user)))
		}
		problems = append(problems, filterFormProblems(filter, user)...)
		if filter.LoadOptions != nil && filter.LoadOptionsUser != user {
			problems = append(problems, filter.Site.At(fmt.Errorf("its table's %s filter's OptionsFunc takes a *%s, but the panel's user is *%s: write it over *%s", filter.Name, filter.LoadOptionsUser.Name(), user.Name(), user.Name())))
		}
	}
	for _, tab := range table.Tabs {
		for _, callback := range tab.Callbacks {
			problems = append(problems, tab.Site.At(callback.Check("its table's "+tab.Name+" tab", model, user)))
		}
	}
	if board := table.Board; board != nil && board.Callback != nil && (board.Callback.Model != model || board.Callback.User != user) {
		problems = append(problems, fmt.Errorf("its table's Board's CanMoveFunc takes a *%s and a *%s, but the resource lists %s for *%s: write it over *%s and *%s", board.Callback.User.Name(), board.Callback.Model.Name(), model.Name(), user.Name(), user.Name(), model.Name()))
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

func filterFormProblems(filter bind.Filter, user reflect.Type) []error {
	var problems []error
	owner := "its table's " + filter.Name + " filter"
	for _, input := range filter.Inputs {
		switch {
		case input.Unique:
			problems = append(problems, input.Site.At(fmt.Errorf("%s can't have the unique rule of %s, which needs a table: remove the rule", owner, input.Field.Column)))
		case input.StateUpdated != nil:
			problems = append(problems, input.Site.At(fmt.Errorf("%s can't run the AfterStateUpdated of %s: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state, so remove it", owner, input.Field.Column)))
		case upload.TakesUploads(input):
			problems = append(problems, input.Site.At(fmt.Errorf("%s can't upload files, as %s does", owner, input.Field.Column)))
		}
	}
	for _, problem := range narrowingProblems(filter.Inputs, user) {
		problems = append(problems, callsite.Within(owner, problem))
	}

	return append(problems, bind.ModalProblems(filter.Inputs, owner)...)
}

// Labels returns the resource's slug and labels.
func (r *Resource[M, U]) Labels() Labels {
	return r.engine.labels
}

func (r *resource) Labels() Labels {
	return r.labels
}

func (r *resource) routeKeyName() string {
	return r.resolved.routeKey
}

// A resource that a function builds afresh boots here, so that its URLs are those of the one that the panel lists.
func (r *resource) bootedKey(record any) (string, error) {
	if err := r.boot(); err != nil {
		return "", err
	}

	return r.routeKeyOf(record)
}

func (r *resource) namingColumns() []string {
	if r.resolved.titleColumn == "" {
		return []string{r.resolved.routeKey}
	}

	return []string{r.resolved.routeKey, r.resolved.titleColumn}
}

func (r *resource) routeKeyOf(record any) (string, error) {
	return r.records.routeKeyOf(r, record)
}

func (tableRecords) routeKeyOf(r *resource, record any) (string, error) {
	key, err := model.RouteKey(record, r.resolved.routeKey)
	if err != nil {
		return "", err
	}

	return fmt.Sprint(key), nil
}

func (r *resource) recordKeyOf(record any) (any, error) {
	return r.records.keyOf(r, record)
}

func (tableRecords) keyOf(r *resource, record any) (any, error) {
	return model.RouteKey(record, r.resolved.keyColumn)
}

func (r *resource) isSimple() bool {
	return r.simple
}

func (r *resource) lockedForm(ctx context.Context, record any) (*schema.Form, error) {
	lock, err := r.formLock(ctx, record)
	if err != nil || lock == nil {
		return nil, err
	}
	form, err := lock.form(r.resolved.declared.Form)
	if err != nil {
		return nil, err
	}

	return &form, nil
}

func (r *resource) formLock(ctx context.Context, record any) (*formLock, error) {
	reason, err := r.formLockReason(ctx, record)
	if err != nil {
		return nil, err
	}
	stored, err := wire.Record(record)
	if err != nil {
		return nil, err
	}
	disabled, err := r.isDisabledFor(ctx, stored)
	if err != nil || reason == "" && !disabled {
		return nil, err
	}
	answer, err := r.schemaAnswer(ctx)
	if err != nil {
		return nil, err
	}
	form, err := r.recordForm(ctx, record)
	if err != nil {
		return nil, err
	}

	return &formLock{Reason: reason, Form: cmp.Or(form, &answer.Form).locked(r.resolved.inputs)}, nil
}

func (r *resource) isDisabledFor(ctx context.Context, stored schema.ResourceRecord) (bool, error) {
	if r.resolved.disabledWhen == nil {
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

	return r.resolved.disabledWhen.Evaluate(bind.InLocale(r.resolved.inputs, values, bind.FirstContentLocale(ctx))), nil
}

// The tenant's records first, then the resource's scope.
func (r *resource) scoped(ctx context.Context) rows.Rows {
	return r.trashScope(ctx, schema.TableQuery{})
}

func (r *resource) includingTrash(ctx context.Context) rows.Rows {
	builder := r.scope(ctx)
	if r.relation != nil {
		builder = builder.WhereIn(r.resolved.keyColumn, r.relation.related().Select(r.resolved.keyColumn))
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
	_, inTenant := tenantOf(ctx)
	if inTenant && r.engine.resolved.keyColumn == "" {
		// Only a panel's boot tells which tenant owns the records.
		return nil, fmt.Errorf("halogen: the %s resource is in no panel that has booted, so its records can't be kept to the tenant: query the value that the panel registers", r.engine.labels.Slug)
	}
	if !inTenant && r.engine.resolved.ownedBy != nil {
		return nil, fmt.Errorf("halogen: the %s resource's records belong to tenants, and the context is under none: query them under a tenant's request, or enter one with the panel's InTenant", r.engine.labels.Slug)
	}

	return rows.Builder[M](r.engine.scoped(ctx)), nil
}

func (r *resource) scope(ctx context.Context) rows.Rows {
	query := r.narrow(ctx, r.model.Query())
	if r.relation != nil && r.relation.underParents != nil {
		query = r.relation.underParents(ctx, query)
	}

	return query
}

// Outside a tenant, a resource that tenants own has no records.
func (r *resource) narrow(ctx context.Context, builder rows.Rows) rows.Rows {
	tenant, ok := tenantOf(ctx)
	switch {
	case ok:
		builder = r.tenantScope(builder, tenant.Key)
	case r.resolved.ownedBy != nil:
		// Tenants own the records, and ctx is under none of them.
		builder = builder.WhereRaw("1 = 0")
	}

	return r.narrowed.Apply(ctx, builder)
}

func (r *resource) tableQuery(req *web.Request) (schema.TableQuery, error) {
	seen, err := r.tableFor(req)
	if err != nil {
		return schema.TableQuery{}, err
	}

	return seen.list.Kept(req, listQuery(req, r.listIn(req))), nil
}

// The key ends the sort, so that a page holds the same records each time.
func (r *resource) listRecords(req *web.Request, query schema.TableQuery) (recordList, error) {
	return newTrace(r, "index").query(req, func(req *web.Request) (recordList, error) { return r.records.listRecords(req, r, query) })
}

func (tableRecords) listRecords(req *web.Request, r *resource, query schema.TableQuery) (recordList, error) {
	return r.index(req, r.listScope(req, query), query, 0)
}

func (tableRecords) widgetRecords(req *web.Request, r *resource, scope *bind.Narrowing, query schema.TableQuery, limit int) (recordList, func() (*schema.TableSummaries, error), error) {
	scoped := r.withinParents(req, r.scoped(req))
	if scope != nil {
		scoped = scope.Apply(req, scoped)
	}
	listing, err := r.index(req, scoped, query, limit)

	return listing, func() (*schema.TableSummaries, error) { return r.widgetSummaries(req, scoped, query, listing) }, err
}

func (r *resource) index(req *web.Request, scoped rows.Rows, query schema.TableQuery, limit int) (recordList, error) {
	seen, err := r.tableFor(req)
	if err != nil {
		return recordList{}, err
	}
	list := seen.list
	query = seen.sorted(query)
	totals := r.totals(req, list.Aggregates)
	var plannerRows []schema.PlannerRow
	switch query.Layout {
	case schema.ListLayoutCalendar:
		scoped = list.Calendar.On(req, scoped, query)
	case schema.ListLayoutPlanner:
		lanes, err := r.lanes(req, &list.Planner.Rows)
		if err != nil {
			return recordList{}, err
		}
		if plannerRows, err = list.Planner.Read(req, lanes, query); err != nil {
			return recordList{}, err
		}
		scoped = list.Planner.On(req, scoped, lanes, query)
	}
	listing, err := bind.List(req, scoped, list, rowQuery(req, list, query), r.resolved.keyColumn, totals)
	if err != nil {
		return recordList{}, err
	}
	columns := r.resolved.indexColumns
	if len(seen.hidden) > 0 {
		// A hidden column's description leaves with it.
		columns = slices.DeleteFunc(indexColumns(r.resolved.routeKey, r.resolved.titleColumn, seen.settings), func(column string) bool { return slices.Contains(seen.hidden, column) })
	}
	indicators, err := r.filterIndicators(req, list, query)
	if err != nil {
		return recordList{}, err
	}
	forms, err := r.filterForms(req, list, query)
	if err != nil {
		return recordList{}, err
	}
	param := "page"
	if r.resolved.list.Cursor {
		param = "cursor"
	}
	page := listPage(req, list.PageSize(query), param)
	var paginator json.Marshaler
	var items []any
	var scroll pagination.ScrollMetadata
	var boardColumns []schema.BoardColumnRecords
	// Whether the page holds every record of the query.
	whole := false
	switch {
	case query.Layout == schema.ListLayoutBoard:
		if items, boardColumns, err = r.boardRecords(req, list, listing, query); err != nil {
			return recordList{}, err
		}
		total := 0
		for _, column := range boardColumns {
			total += int(column.Total)
		}
		paginator = pagination.New(items, total, pagination.Page{Number: 1, Size: max(total, 1)}).Map(bind.BlankRow)
	case query.Layout == schema.ListLayoutCalendar, query.Layout == schema.ListLayoutPlanner:
		var total int
		if items, total, err = r.recordsOfDays(req, list, listing); err != nil {
			return recordList{}, err
		}
		paginator = pagination.New(items, total, pagination.Page{Number: 1, Size: max(total, 1)}).Map(bind.BlankRow)
	case limit > 0:
		page.Number, page.Size = 1, limit
		found, err := listing.Get(req, 0, limit+1)
		if err != nil {
			return recordList{}, err
		}
		simple := pagination.NewSimple(found, page)
		paginator, items = simple.Map(bind.BlankRow), simple.Items()
	case r.resolved.list.Cursor:
		cursor, err := r.cursorPage(req, listing, page, query)
		if err != nil {
			return recordList{}, err
		}
		paginator, items, scroll = cursor.WithQueryString().Map(bind.BlankRow), cursor.Items(), cursor.ScrollMetadata()
	case r.resolved.list.Simple:
		found, err := listing.Get(req, page.Offset(), page.Size+1)
		if err != nil {
			return recordList{}, err
		}
		simple := pagination.NewSimple(found, page)
		whole = page.Number <= 1 && !simple.HasMorePages()
		paginator, items = simple.WithQueryString().Map(bind.BlankRow), simple.Items()
	default:
		counted, err := r.paginate(req, listing, page, query.Total)
		if err != nil {
			return recordList{}, err
		}
		whole = page.Number <= 1 && !counted.HasMorePages()
		paginator, items = counted.WithQueryString().Map(bind.BlankRow), counted.Items()
	}
	var parents schema.RecordParents
	if whole && list.Tree != nil && list.IsUntouched(query) {
		if parents, err = r.recordParents(list.Tree, items); err != nil {
			return recordList{}, err
		}
	}
	if err := r.loadAggregates(req, items, list.Aggregates, totals.Values); err != nil {
		return recordList{}, err
	}
	if err := r.keepShown(req, items, list.Relations(query)); err != nil {
		return recordList{}, err
	}
	trends, err := r.listTrends(req, items, list.Trends)
	if err != nil {
		return recordList{}, err
	}
	joined, err := r.joinRowsOf(req, list.JoinRows, items)
	if err != nil {
		return recordList{}, err
	}
	records, err := rowWriter{list: list, columns: columns, whole: r.wholeRecords, title: r.addTitle, joined: joined}.write(req, paginator, items)
	if err != nil {
		return recordList{}, err
	}
	for i, row := range recordRows(records) {
		for name, lines := range trends {
			row[name] = lines[i]
		}
		if err := bind.TranslateRecord(req, items[i], row, list.Translatable); err != nil {
			return recordList{}, err
		}
		if err := r.addTranslatedTitle(req, row, items[i]); err != nil {
			return recordList{}, err
		}
		if color := list.LayoutColor(query, items[i]); color != "" {
			if row[schema.LayoutColor], err = json.Marshal(color); err != nil {
				return recordList{}, err
			}
		}
	}

	return recordList{Records: records, scroll: scroll, BoardColumns: boardColumns, PlannerRows: plannerRows, Parents: parents, Rows: items, FilterForms: forms, FilterIndicators: indicators, SearchCapped: listing.Capped, CellIcons: list.CellIcons(recordRows(records))}, err
}

func (r *resource) paginate(ctx context.Context, listing bind.Listing, page pagination.Page, counted *int64) (*pagination.Paginator[any], error) {
	var items []any
	number, total, err := bind.NumberedPage{
		Number: page.Number, Size: page.Size, Total: counted,
		CountLimit: r.resolved.list.CountLimit, Reverses: listing.Reverses(), Count: listing.Count,
		Read: func(ctx context.Context, window bind.Window) (int, error) {
			var err error
			items, err = listing.Window(ctx, window)
			return len(items), err
		},
	}.Get(ctx)
	if err != nil {
		return nil, err
	}
	page.Number = number

	return pagination.New(items[:min(len(items), page.Size)], total, page), nil
}

func (r *resource) filterIndicators(ctx context.Context, list *bind.Table, query schema.TableQuery) (map[string][]schema.FilterIndicator, error) {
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

// The forms' values in query, or nil for a table without a filter with a form.
func (r *resource) filterForms(ctx context.Context, list *bind.Table, query schema.TableQuery) (map[string]schema.FilterForm, error) {
	if !hasFilterForms(list) {
		return nil, nil
	}
	forms := map[string]schema.FilterForm{}
	for _, filter := range list.Filters {
		value, ok := query.Filters[filter.Name]
		if !ok || filter.FormValues == nil {
			continue
		}
		values, err := filter.FormValues(ctx, value)
		if err != nil {
			return nil, err
		}
		if values == nil {
			continue
		}
		access, err := bind.ResolveAccess(ctx, filter.Inputs)
		if err != nil {
			return nil, err
		}
		access.Hide(values)
		labels, err := formLabels(ctx, filter.Inputs, schema.OperationCreate, access, values)
		if err != nil {
			return nil, err
		}
		forms[filter.Name] = schema.FilterForm{Values: values, OptionLabels: labels}
	}

	return forms, nil
}

func hasFilterForms(list *bind.Table) bool {
	return slices.ContainsFunc(list.Filters, func(filter bind.Filter) bool { return filter.FormValues != nil })
}

// Counts that fail are reported and left out, as shownBadge does.
func (r *resource) tabCounts(ctx context.Context) (schema.Nullable[map[string]int64], error) {
	counts, err := r.records.countTabs(ctx, r)
	if err != nil {
		laravel.Report(ctx, err)

		return schema.Null[map[string]int64](), nil
	}

	return schema.NewNullable(counts), nil
}

func (tableRecords) countTabs(ctx context.Context, r *resource) (map[string]int64, error) {
	var names []string
	var kept []*db.Query
	key := bind.TableOf(r.model.Type()) + "." + r.resolved.keyColumn
	for _, tab := range r.resolved.list.Tabs {
		if !tab.BadgeCount {
			continue
		}
		names = append(names, tab.Name)
		kept = append(kept, bind.Constrain(ctx, r.listScope(ctx, schema.TableQuery{}), tab.Constraints).Reorder().Select(key))
	}
	counts, err := bind.Counts(ctx, kept, r.resolved.list.CountLimit)
	if err != nil {
		return nil, err
	}
	byTab := make(map[string]int64, len(names))
	for i, name := range names {
		byTab[name] = counts[i]
	}

	return byTab, nil
}

func (r *resource) matching(ctx context.Context, query schema.TableQuery) (rows.Rows, error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return nil, err
	}
	return r.summaryRows(ctx, r.listScope(ctx, query), table.list, query)
}

func project(record schema.ResourceRecord, columns []string) schema.ResourceRecord {
	projected := schema.ResourceRecord{}
	for _, column := range columns {
		if value, ok := record[column]; ok {
			projected[column] = value
		}
	}

	return projected
}

func (r *resource) find(ctx context.Context, key string) (any, error) {
	return r.records.findRecord(ctx, r, key)
}

func (tableRecords) findRecord(ctx context.Context, r *resource, key string) (any, error) {
	record, err := r.includingTrash(ctx).FromRouteBy(ctx, key, r.resolved.routeKey)
	if err != nil {
		return nil, err
	}

	return record, r.loadRelated(ctx, record)
}

// attributes is record as by reads it, with its title and version. A key past JavaScript's exact integers travels as its
// text.
func (r *resource) attributes(ctx context.Context, by reader, record any) (schema.ResourceRecord, error) {
	access, err := r.accessOn(ctx, by, record)
	if err != nil {
		return nil, err
	}
	attributes, err := r.editAttributes(ctx, record)
	if err != nil {
		return nil, err
	}
	if err := r.itemsForProcessing(attributes); err != nil {
		return nil, err
	}
	// A save compares the stored record's version, whatever the page shows.
	version, err := r.shownAt(ctx, record, r.formVersion)
	if err != nil {
		return nil, err
	}
	filled, attributes, err := r.fill(ctx, record, attributes)
	if err != nil {
		return nil, err
	}
	if err := r.addTitle(ctx, attributes, record); err != nil {
		return nil, err
	}
	if attributes, err = r.whole(filled, attributes); err != nil {
		return nil, err
	}
	if err := r.addJoinRow(ctx, attributes, record); err != nil {
		return nil, err
	}
	if err := r.addJoinRowItems(ctx, attributes, record); err != nil {
		return nil, err
	}
	if err := r.hideItemPasswords(ctx, joinedInputs(r.resolved.inputs), attributes, record); err != nil {
		return nil, err
	}
	access.Hide(attributes)
	if err := r.addTranslatedTitle(ctx, attributes, record); err != nil {
		return nil, err
	}
	if version != nil {
		attributes[schema.RecordVersionKey] = version
	}

	return attributes, nil
}

// fill is attributes, the edit page's values of record, as MutateBeforeFill leaves them on a copy of it, which it answers
// too. Whatever shows the form the record's values shows these: the hook may mask one, or turn it into what its
// counterpart before a save turns back.
func (r *resource) fill(ctx context.Context, record any, attributes schema.ResourceRecord) (any, schema.ResourceRecord, error) {
	if r.lifecycle.mutateBeforeFill == nil {
		return record, attributes, nil
	}
	filled := r.model.Copy(record)
	values := &bind.FormValues{Written: recordInputs(r.resolved.inputs)}
	if r.newExtra != nil {
		values.Extra = r.newExtra()
		ctx = bind.WithExtra(ctx, values.Extra)
	}
	if err := r.lifecycle.mutateBeforeFill(ctx, filled, values, record); err != nil {
		return nil, nil, err
	}
	if values.Err != nil {
		return nil, nil, fmt.Errorf("halogen: the %s resource's MutateBeforeFill: %w", r.labels.Slug, values.Err)
	}
	attributes, err := r.shownAttributes(ctx, filled, record)
	if err != nil {
		return nil, nil, err
	}

	return filled, attributes, r.addExtra(attributes, values)
}

// A page can't send back more items than a save processes.
func (r *resource) itemsForProcessing(attributes schema.ResourceRecord) error {
	lists := map[string]any{}
	for _, input := range r.resolved.inputs {
		value := attributes[input.Field.Column]
		if input.Items == nil || len(value) == 0 {
			continue
		}
		var list any
		if err := json.Unmarshal(value, &list); err != nil {
			return err
		}
		lists[input.Field.Column] = list
	}

	return validate.ItemsForProcessing(r.resolved.inputs, lists)
}

func (r *resource) addTitle(ctx context.Context, attributes schema.ResourceRecord, record any) error {
	if r.titleFunc == nil {
		return nil
	}
	encoded, err := json.Marshal(r.titleFunc(ctx, record))
	attributes[schema.RecordTitle] = encoded

	return err
}

// editAttributes are the values of record that its form shows, without its passwords, which no read returns.
func (r *resource) editAttributes(ctx context.Context, record any) (schema.ResourceRecord, error) {
	return r.shownAttributes(ctx, record, record)
}

// shownAttributes are the editAttributes of filled, what MutateBeforeFill leaves of stored.
func (r *resource) shownAttributes(ctx context.Context, filled, stored any) (schema.ResourceRecord, error) {
	attributes, err := r.formAttributes(filled)
	if err != nil {
		return nil, err
	}

	for _, input := range r.resolved.inputs {
		if input.Password {
			delete(attributes, input.Field.Column)
		}
	}

	return attributes, r.hideItemPasswords(ctx, r.resolved.inputs, attributes, stored)
}

// formAttributes are the values of record that its form writes, its passwords too, which its version covers.
func (r *resource) formAttributes(record any) (schema.ResourceRecord, error) {
	all, err := wire.Record(record)
	if err != nil {
		return nil, err
	}
	columns, inputs := r.namingColumns(), recordInputs(r.resolved.inputs)
	for _, input := range inputs {
		columns = append(columns, input.Field.Column)
	}
	projected := project(all, columns)

	return projected, formatStates(inputs, projected)
}

// formatStates turns the values of inputs in attributes from what the record stores into what the form starts with.
func formatStates(inputs []bind.Input, attributes schema.ResourceRecord) error {
	for _, input := range inputs {
		if input.Format == nil {
			continue
		}
		formatted, err := input.Format(attributes[input.Field.Column])
		if err != nil {
			return err
		}
		if formatted == nil {
			delete(attributes, input.Field.Column)
		} else {
			attributes[input.Field.Column] = formatted
		}
	}

	return nil
}

func (r *resource) authorizeViewAny(ctx context.Context) error {
	if r.policy.guestViewAny != nil {
		return r.asksAnyone(ctx, "view_any", r.policy.guestViewAny, nil)
	}
	if r.policy.viewAny == nil {
		return auth.DenyAsNotFound()
	}

	return r.asks(ctx, "view_any", r.policy.viewAny, nil)
}

func (r *resource) authorizeCreate(ctx context.Context) error {
	if r.pages.withoutCreate {
		return auth.DenyAsNotFound()
	}

	return r.asks(ctx, "create", r.policy.create, nil)
}

// authorizeViewPage asks whether the user may open record's View page, beside
// its modal, which a resource may leave out. What else reads the record asks
// for RecordAbilityView.
func (r *resource) authorizeViewPage(ctx context.Context, record any) error {
	if r.pages.withoutView {
		return auth.DenyAsNotFound()
	}

	return r.authorize(ctx, schema.RecordAbilityView, record)
}

// A policy without View lets the users view the records they may update.
func (r *resource) authorize(ctx context.Context, ability schema.RecordAbility, record any) error {
	if accountflows.IsGuest(ctx) && ability != schema.RecordAbilityView {
		return auth.Deny("Forbidden")
	}
	if r.policy.guestView != nil && ability == schema.RecordAbilityView {
		return r.asksAnyone(ctx, "view", r.policy.guestView, record)
	}
	var of policyAbility
	name := string(ability)
	switch ability {
	case schema.RecordAbilityView:
		of = r.policy.view
		if of == nil {
			of, name = r.policy.update, string(schema.RecordAbilityUpdate)
		}
	case schema.RecordAbilityUpdate:
		of = r.policy.update
	case schema.RecordAbilityDelete:
		of = r.policy.delete
	default:
		return fmt.Errorf("halogen: %q is no record ability", ability)
	}
	if of == nil {
		return auth.DenyAsNotFound()
	}

	return r.asks(ctx, name, of, record)
}
