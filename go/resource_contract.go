package halogen

import (
	"context"
	"encoding/json/jsontext"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/pagination"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/doctor"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// PanelResource is a resource that a panel of the users of type U lists:
// what NewResource and NewStoreResource return, whatever their model or
// store. Only they implement it, so a panel refuses a resource of another
// user type at compile time.
type PanelResource[U auth.Authenticatable] interface {
	// Labels returns the resource's slug, the segment of its URLs, and its
	// labels, whose In reads a catalog's in a request's locale.
	Labels() Labels
	panelResource() resourceFor[U]
}

// panelResource returns the resource as its panel reads it.
func (r *Resource[M, U]) panelResource() resourceFor[U] {
	return r
}

// storedRuntime is a store resource, of any record and user type, which
// wraps the resource that the panel reads.
type storedRuntime interface {
	storedResource() anyResource
}

// runtimeOf returns value, a value that NewResource or NewStoreResource
// returned, as the panel reads it, and false for any other value.
func runtimeOf(value any) (anyResource, bool) {
	switch value := value.(type) {
	case anyResource:
		return value, true
	case storedRuntime:
		return value.storedResource(), true
	}

	return nil, false
}

// resourceFor is a resource of the users of type U, as a panel reads it.
type resourceFor[U auth.Authenticatable] interface {
	anyResource
	subPages() []subPage[U]
	recordPages() []anyRecordPage[U]
	resourceChecks() []abilityCheck[U]
	originAt(req *web.Request, p *Panel[U]) origin
	transfers[U]
	// parent returns the resource that the resource nests under, or nil.
	parent() resourceFor[U]
	// parentRecord returns a bound nested resource's parent resource, the
	// parent record, its route key and the resource's own slug, or a nil
	// resource.
	parentRecord() (resourceFor[U], any, string, string)
	nestUnder(ctx context.Context, base, key string) (resourceFor[U], error)
}

// anyResource is how the panel reads a resource of any model and user type.
// A record crosses it as an any, which holds the resource's *M.
type anyResource interface {
	Labels() Labels
	modelType() reflect.Type
	// boot resolves the resource's form and table over its model, once, and
	// returns every problem of its configuration.
	boot() error

	// Its records' keys and pages.
	routeKeyName() string
	routeKeyOf(record any) (string, error)
	recordKeyOf(record any) (any, error)
	isSimple() bool
	isStored() bool
	hasEditPage() bool
	recordTitle(record any) (string, error)

	// Its schema.
	declaredFor(ctx context.Context) (schema.Resource, error)
	declaredSchema() any
	formInputs() []bind.Input
	uploadInputs() []bind.Input
	firstUpload() string
	columnNames() []string
	fieldAccess(ctx context.Context) (bind.Access, error)
	guestForm(ctx context.Context) (schema.Form, error)
	lockedForm(ctx context.Context, record any) (*schema.Form, error)
	formLockReason(ctx context.Context, record any) (string, error)
	updateState(ctx context.Context, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error)
	pageHeading(ctx context.Context, page RecordLessPage) (*schema.PageHeading, error)
	recordPageHeading(ctx context.Context, operation schema.Operation, record any) (*schema.PageHeading, error)
	placedWidgets() (header, footer []bind.Widget)
	modalSelects() []modalSelect
	hostComponents() []string
	defaultFuncColumns() []string
	requiredColumnsProblem() error

	// Its navigation.
	navigationItem(ctx context.Context, base string) schema.NavigationItem
	navigationPlace() navigationPlacement
	hasNavigationBadge() bool
	navigationBadge(ctx context.Context) (*schema.NavigationBadge, error)
	// isNested reports whether the resource nests under another's records.
	isNested() bool
	parentLabels() (Labels, bool)
	parentBadgeFunc() func(context.Context, any) (*schema.NavigationBadge, error)
	nestedRoute() (string, string, bool, error)
	scopedKeys(ctx context.Context, column string) any
	tenantSubscription() *bool

	// Its reads, each within its scope.
	tableQuery(req *web.Request) schema.TableQuery
	listRecords(req *web.Request, query schema.TableQuery) (recordList, error)
	find(ctx context.Context, key string) (any, error)
	findByKey(ctx context.Context, key string) (any, error)
	tabCounts(ctx context.Context) (map[string]int64, error)
	attributes(ctx context.Context, record any) (schema.ResourceRecord, error)
	narrowQuery(ctx context.Context, query any) any
	aggregateRows(scope string) (*db.Query, string)
	selectedInput(req *web.Request, field bind.Field, input any) (any, error)
	cellRelationships(ctx context.Context) (map[string]bind.Editable, error)
	liveEvents() []bind.LiveEvent

	// Its writes.
	store(req *web.Request) (any, error)
	update(req *web.Request, record any) error
	destroy(ctx context.Context, record any) error
	databaseTransactions(panel bool) bool
	checksVersion() bool

	// What the user may do with it.
	authorizeViewAny(ctx context.Context) error
	authorizeCreate(ctx context.Context) error
	authorize(ctx context.Context, ability schema.RecordAbility, record any) error
	authorizeExport(ctx context.Context) error
	authorizeImport(ctx context.Context) error
	authorizeTransfer(ctx context.Context, builtin bind.Builtin) error

	// Its soft deletes.
	hasSoftDeletes() bool
	isTrashed(record any) bool
	authorizeRestore(ctx context.Context, record any) error
	authorizeForceDelete(ctx context.Context, record any) error
	restore(ctx context.Context, record any) error
	forceDelete(ctx context.Context, record any) error

	// Its relationship options.
	fieldRelated(field string) (reflect.Type, bool)
	fieldOptions(ctx context.Context, field string, query optionsQuery) ([]schema.SelectOption, error)
	fieldSearches(field string) bool
	filterRelated(filter string) (reflect.Type, bool)
	filterOptions(ctx context.Context, filter string, query optionsQuery) ([]schema.SelectOption, error)
	filterPreloads(filter string) bool
	optionLabels(ctx context.Context, record any) (schema.OptionLabels, error)
	fieldOptionLabels(ctx context.Context, field string, keys []string) ([]schema.SelectOption, error)
	guestOptionLabels(ctx context.Context, record any, lists func(model reflect.Type) (bool, error)) (schema.OptionLabels, error)
	optionForms(ctx context.Context) (map[string]optionForm, error)

	// Its relation managers.
	relationManagers() []registeredManager
	isCombinedWithFormTabs() bool
	unlink(ctx context.Context, builtin bind.Builtin, record any) error
	relatedModels() []reflect.Type
	relationshipsTo(model reflect.Type) (fields, filters []string)

	// Its tenancy.
	hasTenantOwnership() bool
	uniqueTenantScope(ctx context.Context) any

	// Its exports and imports.
	hasTransfers() bool
	transferDisks() [][2]string
	notifiedTransfers() []string
	importBytes() int64
	doctorImports() []string
	placeTransfers(at origin)

	// Its global search, activity log, discussions and collaboration.
	globalSearchOrder() (int, bool)
	searchGlobally(ctx context.Context, text string) ([]GlobalSearchResult, error)
	hasActivityLog() bool
	authorizeActivity(ctx context.Context, record any) error
	activityReach(ctx context.Context, keys []string) (map[string]ActivityReach, error)
	activitySchema(ctx context.Context) (schema.Resource, func(schema.ResourceRecord), error)
	activityFields() []string
	hasDiscussions() bool
	discussion(ctx context.Context, key DiscussionKey) (*RecordDiscussion, error)
	existingKeys(ctx context.Context, keys []string) ([]string, error)
	collaborativeFields() []string
	joinDocument(ctx context.Context, routeKey, field string) (string, error)

	// Its doctor's findings.
	inspect(ctx context.Context) ([]string, []doctor.Policy, error)
}

// recordList is a page of a resource's records: as the list's records prop
// sends them, each with its route key and its table's columns, and as the
// resource reads them, with the chips that say what its filters keep and
// whether a search engine found more records than the list reads.
type recordList struct {
	scroll           pagination.ScrollMetadata
	Records          schema.Records
	Rows             []any
	FilterIndicators map[string][]schema.FilterIndicator
	SearchCapped     bool
}
