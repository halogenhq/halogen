package halogen

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// StoreResource is a resource over the records that a store keeps, which
// NewStoreResource returns. Its setters are a model's resource's that a
// store serves: its pages, form, table, infolist, policy, actions, widgets,
// what it opens to the HTTP API and the MCP server, hooks, navigation and
// labels. What reads a model's table, such as a query scope, lenses, soft
// deletes, global search, relation managers, exports and imports, tenant
// ownership, reordering, a parent resource and a version column, is no setter
// of it.
type StoreResource[R any, U auth.Authenticatable] struct {
	resource *Resource[R, U]
}

// NewStoreResource returns a resource over the records that store keeps,
// keyed by the field that key points to, which names a record in the
// resource's URLs and ends every sort of its list. Its slug and labels
// derive from R's name as a model's do:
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
// the store's version with no row to lock. An Undoable action's undo puts the
// record back through the store's Update. A store has no query to select
// every matching record by.
func NewStoreResource[R any, U auth.Authenticatable, K any](store TableSource[R, U], key func(p *R) *K) *StoreResource[R, U] {
	r := For[U]().NewResource[R]()
	r.engine.records = storeOf(store, func(probe *bind.Probe, p *R) (bind.Field, error) { return probe.Resolve(key(p)) })
	// The list offers the bulk actions that the host gives it alone.
	r.engine.placeActions(placeToolbar, nil)

	return &StoreResource[R, U]{resource: r}
}

// Labels returns the resource's slug and labels.
func (s *StoreResource[R, U]) Labels() Labels {
	return s.resource.Labels()
}

func (s *StoreResource[R, U]) panelResource(*Panel[U]) *resource {
	return s.resource.engine
}

func (s *StoreResource[R, U]) declared() any {
	return s.resource.engine
}

// BindResourceItem returns the resource as a navigation item names it.
func (s *StoreResource[R, U]) BindResourceItem() bind.NavigationTarget {
	return s.resource.BindResourceItem()
}

// BindParentItem returns the resource as a navigation item's parent names it.
func (s *StoreResource[R, U]) BindParentItem() bind.NavigationTarget {
	return s.resource.BindParentItem()
}

// Clone returns a copy of the resource, as [Resource.Clone] does.
func (s *StoreResource[R, U]) Clone() *StoreResource[R, U] {
	return &StoreResource[R, U]{resource: s.resource.Clone()}
}

// Slug sets the segment of the resource's URLs, as [Resource.Slug] does.
func (s *StoreResource[R, U]) Slug(slug string) *StoreResource[R, U] {
	s.resource.Slug(slug)

	return s
}

// ModelLabel sets the name of one record, as [Resource.ModelLabel] does.
func (s *StoreResource[R, U]) ModelLabel[T i18n.Words](label T) *StoreResource[R, U] {
	s.resource.ModelLabel(label)

	return s
}

// PluralModelLabel sets the name of several records, as
// [Resource.PluralModelLabel] does.
func (s *StoreResource[R, U]) PluralModelLabel[T i18n.Words](label T) *StoreResource[R, U] {
	s.resource.PluralModelLabel(label)

	return s
}

// NavigationLabel sets the label of the resource's item in the panel's
// navigation, as [Resource.NavigationLabel] does.
func (s *StoreResource[R, U]) NavigationLabel[T i18n.Words](label T) *StoreResource[R, U] {
	s.resource.NavigationLabel(label)

	return s
}

// NavigationGroup puts the resource's item in a group of the sidebar, as
// [Resource.NavigationGroup] does.
func (s *StoreResource[R, U]) NavigationGroup[T i18n.Words](label T) *StoreResource[R, U] {
	s.resource.NavigationGroup(label)

	return s
}

// NavigationSort places the resource's item among its group's, as
// [Resource.NavigationSort] does.
func (s *StoreResource[R, U]) NavigationSort(sort int) *StoreResource[R, U] {
	s.resource.NavigationSort(sort)

	return s
}

// NavigationIcon sets the icon of the resource's item, as
// [Resource.NavigationIcon] does.
func (s *StoreResource[R, U]) NavigationIcon(icon schema.Icon) *StoreResource[R, U] {
	s.resource.NavigationIcon(icon)

	return s
}

// NavigationActiveIcon sets the icon of the resource's item while its pages
// are open, as [Resource.NavigationActiveIcon] does.
func (s *StoreResource[R, U]) NavigationActiveIcon(icon schema.Icon) *StoreResource[R, U] {
	s.resource.NavigationActiveIcon(icon)

	return s
}

// NavigationParentItem shows the resource's item under the item of parent,
// as [Resource.NavigationParentItem] does.
func (s *StoreResource[R, U]) NavigationParentItem(parent PanelResource[U]) *StoreResource[R, U] {
	s.resource.NavigationParentItem(parent)

	return s
}

// NavigationBadgeFunc shows a badge beside the resource's item, as
// [Resource.NavigationBadgeFunc] does.
func (s *StoreResource[R, U]) NavigationBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *StoreResource[R, U] {
	s.resource.NavigationBadgeFunc(badge)

	return s
}

// WithoutNavigation leaves the resource's item out of the sidebar, as
// [Resource.WithoutNavigation] does.
func (s *StoreResource[R, U]) WithoutNavigation() *StoreResource[R, U] {
	s.resource.WithoutNavigation()

	return s
}

// Cluster files the resource in c, as [Resource.Cluster] does.
func (s *StoreResource[R, U]) Cluster(c *Cluster) *StoreResource[R, U] {
	s.resource.Cluster(c)

	return s
}

// RequiresTenantSubscription opens the resource's pages to the tenants
// whose subscription is active, as [Resource.RequiresTenantSubscription]
// does.
func (s *StoreResource[R, U]) RequiresTenantSubscription() *StoreResource[R, U] {
	s.resource.RequiresTenantSubscription()

	return s
}

// WithoutTenantSubscription opens the resource's pages whatever the
// tenant's subscription, as [Resource.WithoutTenantSubscription] does.
func (s *StoreResource[R, U]) WithoutTenantSubscription() *StoreResource[R, U] {
	s.resource.WithoutTenantSubscription()

	return s
}

// API sets what the resource opens to the scripts of a panel with an HTTP
// API, as [Resource.API] does. The store finds, writes and deletes each
// record as it does for the panel's pages.
func (s *StoreResource[R, U]) API[A APIAccess](access func(p *R) A) *StoreResource[R, U] {
	s.resource.API(access)

	return s
}

// AI sets what the resource opens to AI, as [Resource.AI] does.
func (s *StoreResource[R, U]) AI[A AIAccess](access func(p *R) A) *StoreResource[R, U] {
	s.resource.AI(access)

	return s
}

// Policy sets what the panel's users may do with the resource's records.
// The resource refuses to boot with a policy that leaves out ViewAny, or
// an ability that its pages and its Delete action need: Create for its
// create page, Update for its edit page, and for its View page without
// View, and Delete for a Delete action.
func (s *StoreResource[R, U]) Policy(policy Policy[R, U]) *StoreResource[R, U] {
	s.resource.Policy(policy)

	return s
}

// Form sets the resource's create and edit form, as [Resource.Form] does.
func (s *StoreResource[R, U]) Form[F FormSchema](build func(p *R) F) *StoreResource[R, U] {
	s.resource.Form(build)

	return s
}

// Table sets the resource's list, as [Resource.Table] does, which the
// store fills.
func (s *StoreResource[R, U]) Table[T TableSchema](build func(p *R) T) *StoreResource[R, U] {
	s.resource.Table(build)

	return s
}

// Infolist sets what the View page shows of a record, as
// [Resource.Infolist] does.
func (s *StoreResource[R, U]) Infolist(build func(p *R) *entries.Infolist) *StoreResource[R, U] {
	s.resource.Infolist(build)

	return s
}

// RecordActions sets the actions of the list's rows, as
// [Resource.RecordActions] does.
func (s *StoreResource[R, U]) RecordActions(items ...action.Item) *StoreResource[R, U] {
	s.resource.RecordActions(items...)

	return s
}

// ToolbarActions sets the bulk actions of the list's toolbar, as
// [Resource.ToolbarActions] does.
func (s *StoreResource[R, U]) ToolbarActions(items ...action.Item) *StoreResource[R, U] {
	s.resource.ToolbarActions(items...)

	return s
}

// IndexHeaderActions sets the actions of the list's header, as
// [Resource.IndexHeaderActions] does.
func (s *StoreResource[R, U]) IndexHeaderActions(items ...action.Item) *StoreResource[R, U] {
	s.resource.IndexHeaderActions(items...)

	return s
}

// CreateHeaderActions sets the actions of the create page's header, as
// [Resource.CreateHeaderActions] does.
func (s *StoreResource[R, U]) CreateHeaderActions(items ...action.Item) *StoreResource[R, U] {
	s.resource.CreateHeaderActions(items...)

	return s
}

// EditHeaderActions sets the actions of the edit page's header, as
// [Resource.EditHeaderActions] does.
func (s *StoreResource[R, U]) EditHeaderActions(items ...action.Item) *StoreResource[R, U] {
	s.resource.EditHeaderActions(items...)

	return s
}

// ViewHeaderActions sets the actions of the View page's header, as
// [Resource.ViewHeaderActions] does.
func (s *StoreResource[R, U]) ViewHeaderActions(items ...action.Item) *StoreResource[R, U] {
	s.resource.ViewHeaderActions(items...)

	return s
}

// WithoutCreatePage keeps the resource from creating records, as
// [Resource.WithoutCreatePage] does.
func (s *StoreResource[R, U]) WithoutCreatePage() *StoreResource[R, U] {
	s.resource.WithoutCreatePage()

	return s
}

// WithoutViewPage leaves out the records' View page, as
// [Resource.WithoutViewPage] does.
func (s *StoreResource[R, U]) WithoutViewPage() *StoreResource[R, U] {
	s.resource.WithoutViewPage()

	return s
}

// WithoutEditPage leaves out the records' edit page, as
// [Resource.WithoutEditPage] does.
func (s *StoreResource[R, U]) WithoutEditPage() *StoreResource[R, U] {
	s.resource.WithoutEditPage()

	return s
}

// Simple creates and edits the records in the list's modal, as
// [Resource.Simple] does.
func (s *StoreResource[R, U]) Simple() *StoreResource[R, U] {
	s.resource.Simple()

	return s
}

// WithoutVersionCheck lets a save write over a record whatever version it
// carries, as [Resource.WithoutVersionCheck] does.
func (s *StoreResource[R, U]) WithoutVersionCheck() *StoreResource[R, U] {
	s.resource.WithoutVersionCheck()

	return s
}

// RecordTitleAttribute names the field that names each record, as
// [Resource.RecordTitleAttribute] does.
func (s *StoreResource[R, U]) RecordTitleAttribute[V any](field func(p *R) *V) *StoreResource[R, U] {
	s.resource.RecordTitleAttribute(field)

	return s
}

// RecordTitleFunc words each record's title, as [Resource.RecordTitleFunc]
// does.
func (s *StoreResource[R, U]) RecordTitleFunc(title func(ctx context.Context, record *R) string) *StoreResource[R, U] {
	s.resource.RecordTitleFunc(title)

	return s
}

// RulesFunc adds rules to the form's field of a column, as
// [Resource.RulesFunc] does.
func (s *StoreResource[R, U]) RulesFunc[V any](field func(p *R) *V, rules func(ctx context.Context, record *R) ([]validation.Rule, error)) *StoreResource[R, U] {
	s.resource.RulesFunc(field, rules)

	return s
}

// FormLockedFunc sets why a record's form is locked, as
// [Resource.FormLockedFunc] does.
func (s *StoreResource[R, U]) FormLockedFunc(locked func(ctx context.Context, record *R) (string, error)) *StoreResource[R, U] {
	s.resource.FormLockedFunc(locked)

	return s
}

// MutateBeforeFill sets the hook that changes the values that the edit and
// View pages start with, as [Resource.MutateBeforeFill] does.
func (s *StoreResource[R, U]) MutateBeforeFill(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *StoreResource[R, U] {
	s.resource.MutateBeforeFill(hook)

	return s
}

// MutateBeforeCreate sets the hook that changes the values that a create
// writes, as [Resource.MutateBeforeCreate] does.
func (s *StoreResource[R, U]) MutateBeforeCreate(hook func(ctx context.Context, data *form.FormData[R]) error) *StoreResource[R, U] {
	s.resource.MutateBeforeCreate(hook)

	return s
}

// MutateBeforeSave sets the hook that changes the values that a save
// writes, as [Resource.MutateBeforeSave] does.
func (s *StoreResource[R, U]) MutateBeforeSave(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *StoreResource[R, U] {
	s.resource.MutateBeforeSave(hook)

	return s
}

// BeforeCreate sets the hook that runs before the store creates a record,
// as [Resource.BeforeCreate] does.
func (s *StoreResource[R, U]) BeforeCreate(hook func(ctx context.Context) error) *StoreResource[R, U] {
	s.resource.BeforeCreate(hook)

	return s
}

// AfterCreate sets the hook that runs once the store created a record, as
// [Resource.AfterCreate] does.
func (s *StoreResource[R, U]) AfterCreate(hook func(ctx context.Context, record *R) error) *StoreResource[R, U] {
	s.resource.AfterCreate(hook)

	return s
}

// BeforeSave sets the hook that runs before the store saves a record, as
// [Resource.BeforeSave] does.
func (s *StoreResource[R, U]) BeforeSave(hook func(ctx context.Context, record *R) error) *StoreResource[R, U] {
	s.resource.BeforeSave(hook)

	return s
}

// AfterSave sets the hook that runs once the store saved a record, as
// [Resource.AfterSave] does.
func (s *StoreResource[R, U]) AfterSave(hook func(ctx context.Context, record *R) error) *StoreResource[R, U] {
	s.resource.AfterSave(hook)

	return s
}

// BeforeDelete sets the hook that runs before the store deletes a record,
// as [Resource.BeforeDelete] does.
func (s *StoreResource[R, U]) BeforeDelete(hook func(ctx context.Context, record *R) error) *StoreResource[R, U] {
	s.resource.BeforeDelete(hook)

	return s
}

// AfterDelete sets the hook that runs once the store deleted a record, as
// [Resource.AfterDelete] does.
func (s *StoreResource[R, U]) AfterDelete(hook func(ctx context.Context, record *R) error) *StoreResource[R, U] {
	s.resource.AfterDelete(hook)

	return s
}

// CreatePageRedirectFunc sends the create page to another page once it
// creates a record, as [Resource.CreatePageRedirectFunc] does.
func (s *StoreResource[R, U]) CreatePageRedirectFunc(redirect func(record *R) RedirectPage) *StoreResource[R, U] {
	s.resource.CreatePageRedirectFunc(redirect)

	return s
}

// EditPageRedirectFunc sends the edit page to another page once it saves a
// record, as [Resource.EditPageRedirectFunc] does.
func (s *StoreResource[R, U]) EditPageRedirectFunc(redirect func(record *R) RedirectPage) *StoreResource[R, U] {
	s.resource.EditPageRedirectFunc(redirect)

	return s
}

// CreatedNotificationFunc replaces the toast of a create, as
// [Resource.CreatedNotificationFunc] does.
func (s *StoreResource[R, U]) CreatedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *StoreResource[R, U] {
	s.resource.CreatedNotificationFunc(notification)

	return s
}

// SavedNotificationFunc replaces the toast of a save, as
// [Resource.SavedNotificationFunc] does.
func (s *StoreResource[R, U]) SavedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *StoreResource[R, U] {
	s.resource.SavedNotificationFunc(notification)

	return s
}

// MaxContentWidth sets how wide the content of the resource's pages is at
// most, as [Resource.MaxContentWidth] does.
func (s *StoreResource[R, U]) MaxContentWidth(width schema.Width) *StoreResource[R, U] {
	s.resource.MaxContentWidth(width)

	return s
}

// WithoutStickyFormActions leaves the form's buttons at the end of the
// create and edit pages, as [Resource.WithoutStickyFormActions] does.
func (s *StoreResource[R, U]) WithoutStickyFormActions() *StoreResource[R, U] {
	s.resource.WithoutStickyFormActions()

	return s
}

// Autosave saves the edit page's form on its own after delay, as
// [Resource.Autosave] does.
func (s *StoreResource[R, U]) Autosave(delay time.Duration) *StoreResource[R, U] {
	s.resource.Autosave(delay)

	return s
}

// PageHeadingFunc words the heading of the list and the create page, as
// [Resource.PageHeadingFunc] does.
func (s *StoreResource[R, U]) PageHeadingFunc(heading func(context.Context, RecordLessPage, *U) (schema.PageHeading, error)) *StoreResource[R, U] {
	s.resource.PageHeadingFunc(heading)

	return s
}

// RecordHeadingFunc words the heading of a record's edit and View pages, as
// [Resource.RecordHeadingFunc] does.
func (s *StoreResource[R, U]) RecordHeadingFunc(heading func(ctx context.Context, operation schema.Operation, user *U, record *R) (schema.PageHeading, error)) *StoreResource[R, U] {
	s.resource.RecordHeadingFunc(heading)

	return s
}

// RecordSubNavigation sets the pages that each record lists above its
// content, as [Resource.RecordSubNavigation] does.
func (s *StoreResource[R, U]) RecordSubNavigation(navigation *SubNavigation[R, U]) *StoreResource[R, U] {
	s.resource.RecordSubNavigation(navigation)

	return s
}

// HeaderWidgets places widgets above the resource's pages, as
// [Resource.HeaderWidgets] does.
func (s *StoreResource[R, U]) HeaderWidgets(widgets ...WidgetItem) *StoreResource[R, U] {
	s.resource.HeaderWidgets(widgets...)

	return s
}

// FooterWidgets places widgets below the resource's pages, as
// [Resource.FooterWidgets] does.
func (s *StoreResource[R, U]) FooterWidgets(widgets ...WidgetItem) *StoreResource[R, U] {
	s.resource.FooterWidgets(widgets...)

	return s
}

// WithoutActivityLog leaves the resource out of the panel's activity log,
// as [Resource.WithoutActivityLog] does.
func (s *StoreResource[R, U]) WithoutActivityLog() *StoreResource[R, U] {
	s.resource.WithoutActivityLog()

	return s
}

// IndexURL returns the URL of the resource's list in the panel of the
// request on ctx, as [Resource.IndexURL] does.
func (s *StoreResource[R, U]) IndexURL(ctx context.Context) (string, error) {
	return s.resource.IndexURL(ctx)
}

// CreateURL returns the URL of the resource's create page in the panel of
// the request on ctx, as [Resource.CreateURL] does.
func (s *StoreResource[R, U]) CreateURL(ctx context.Context, fill ...func(data *form.FormData[R])) (string, error) {
	return s.resource.CreateURL(ctx, fill...)
}

// EditURL returns the URL of record's edit page in the panel of the
// request on ctx, as [Resource.EditURL] does.
func (s *StoreResource[R, U]) EditURL(ctx context.Context, record *R) (string, error) {
	return s.resource.EditURL(ctx, record)
}

// ViewURL returns the URL of record's View page in the panel of the
// request on ctx, as [Resource.ViewURL] does.
func (s *StoreResource[R, U]) ViewURL(ctx context.Context, record *R) (string, error) {
	return s.resource.ViewURL(ctx, record)
}

// IndexURLIn returns the URL of the resource's list in panel, as
// [Resource.IndexURLIn] does.
func (s *StoreResource[R, U]) IndexURLIn(ctx context.Context, panel *Panel[U]) (string, error) {
	return s.resource.IndexURLIn(ctx, panel)
}

// CreateURLIn returns the URL of the resource's create page in panel, as
// [Resource.CreateURLIn] does.
func (s *StoreResource[R, U]) CreateURLIn(ctx context.Context, panel *Panel[U], fill ...func(data *form.FormData[R])) (string, error) {
	return s.resource.CreateURLIn(ctx, panel, fill...)
}

// EditURLIn returns the URL of record's edit page in panel, as
// [Resource.EditURLIn] does.
func (s *StoreResource[R, U]) EditURLIn(ctx context.Context, panel *Panel[U], record *R) (string, error) {
	return s.resource.EditURLIn(ctx, panel, record)
}

// ViewURLIn returns the URL of record's View page in panel, as
// [Resource.ViewURLIn] does.
func (s *StoreResource[R, U]) ViewURLIn(ctx context.Context, panel *Panel[U], record *R) (string, error) {
	return s.resource.ViewURLIn(ctx, panel, record)
}

// ActionURL returns the URL of the resource's list that opens the modal of
// the record action A on record, as [Resource.ActionURL] does.
func (s *StoreResource[R, U]) ActionURL[A recordAuthorizer[R, U]](ctx context.Context, record *R) (string, error) {
	return s.resource.ActionURL[A](ctx, record)
}

// RunURL returns the URL that runs the record action A on record, as
// [Resource.RunURL] does.
func (s *StoreResource[R, U]) RunURL[A recordAuthorizer[R, U]](ctx context.Context, record *R) (string, error) {
	return s.resource.RunURL[A](ctx, record)
}
