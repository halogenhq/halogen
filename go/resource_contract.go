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
	"halogenhq.dev/halogen/internal/development"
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
	panelResource(*Panel[U]) anyResource
}

func (r *Resource[M, U]) panelResource(*Panel[U]) anyResource {
	return r
}

// hostDeclared is what a host names a resource or a page by where a setter takes one of any type.
type hostDeclared interface {
	declared() any
}

func engineOf(value any) any {
	if value, ok := value.(hostDeclared); ok {
		return value.declared()
	}

	return value
}

func runtimeOf(value any) (anyResource, bool) {
	resource, ok := engineOf(value).(anyResource)

	return resource, ok
}

// A record crosses it as an any, which holds the resource's *M.
type anyResource interface {
	Labels() Labels
	modelType() reflect.Type
	boot() error
	// The same for a resource and its clones.
	registration() any

	// Its records' keys and pages.
	routeKeyName() string
	routeKeyOf(record any) (string, error)
	recordKeyOf(record any) (any, error)
	isSimple() bool
	isStored() bool
	hasEditPage() bool
	recordTitle(record any) (string, error)

	// Its schema.
	answering
	schemaAnswer(ctx context.Context) (*schemaAnswer, error)
	declaredFor(ctx context.Context) (schema.Resource, error)
	declaredSchema() any
	// The route key's column, and the record title attribute's when there is one.
	namingColumns() []string
	formInputs() []bind.Input
	uploadInputs() []bind.Input
	firstUpload() string
	columnNames() []string
	filledWith(ctx context.Context, fill map[string]any) (map[string]jsontext.Value, error)
	lockedForm(ctx context.Context, record any) (*schema.Form, error)
	formLock(ctx context.Context, record any) (*formLock, error)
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
	viewsByUpdate(ctx context.Context) bool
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
	discussionOn(ctx context.Context, record any, may func(schema.RecordAbility) error) (*RecordDiscussion, error)
	existingKeys(ctx context.Context, keys []string) ([]string, error)
	collaborativeFields() []string
	joinDocument(ctx context.Context, routeKey, field string) (string, error)

	// Its doctor's findings.
	inspect(ctx context.Context) ([]string, []doctor.Policy, error)

	// What halogen:mcp reads of it.
	development(ctx context.Context) development.Resource
	developmentPages() []string
	developmentSchema(ctx context.Context) (schema.Resource, error)
	infolistFor(ctx context.Context) (*schema.Infolist, error)
	componentAbilities() []development.ComponentAbility

	subPages() []subPage
	recordPages() []anyRecordPage
	resourceChecks() []abilityCheck
	originAt(req *web.Request, p *panel) origin
	transfers
	parent() anyResource
	// A bound nested resource's parent, its record, the record's route key and the resource's own slug.
	parentRecord() (anyResource, any, string, string)
	nestUnder(ctx context.Context, base, key string) (anyResource, error)
}

type recordList struct {
	scroll           pagination.ScrollMetadata
	Records          schema.Records
	Rows             []any
	FilterIndicators map[string][]schema.FilterIndicator
	SearchCapped     bool
	// The icons that the columns' functions give the cells of the page's records.
	CellIcons []schema.Icon
}
