package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"maps"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"sync"
	"time"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

// resourcePages answers a resource's routes in a panel.
type resourcePages[U auth.Authenticatable] struct {
	panel    *Panel[U]
	resource resourceFor[U]
	// manager is the relation manager whose resource of an owner's related
	// records resource is, nil for a resource's own pages.
	manager relationManaging
}

// index answers the resource's list: the page of records that the query
// string asks for, with what the user may do with each, and for a simple
// resource the modal that creates and edits its records, which the list
// asks for as it opens, or at once when the URL names it with ?create or
// ?edit={key}. The records and what goes with them are lazy props over one
// read of the page, so that a partial reload that asks for none of them,
// such as the bell's, a badge's or a widget's, reads no record.
func (pg *resourcePages[U]) index(r *web.Request) *web.Response {
	resource := pg.resource
	trace := newTrace(resource, "index")
	if err := trace.authorize(r, func(r *web.Request) error { return resource.authorizeViewAny(r) }); err != nil {
		return web.Fail(err)
	}
	declared, err := resource.declaredFor(r)
	if err != nil {
		return web.Fail(err)
	}
	view, err := pg.defaultView(r, declared.Table)
	if err != nil {
		return web.Fail(err)
	}
	if view != nil {
		return view
	}
	query := pg.panel.accounts.GuestQuery(r, resource.tableQuery(r), declared.Table)
	lazyLoaded := deref(declared.Table.LazyLoaded)
	rows := sync.OnceValues(func() (indexRows, error) { return pg.rows(r, trace, query) })
	// The list's states hold its toolbar's too, which run on no record.
	headerStates, err := pg.recordLessStates(r, placeIndexHeader, placeToolbar)
	if err != nil {
		return web.Fail(err)
	}
	headerActions, err := actionSchema(r, pg.placed(placeIndexHeader))
	if err != nil {
		return web.Fail(err)
	}
	headerWidgets, footerWidgets, widgetProps, err := pg.widgets(r, widgets.PageIndex, &query)
	if err != nil {
		return web.Fail(err)
	}
	page := pages.ResourcesIndex{
		ActionStates:  headerStates,
		HeaderActions: headerActions,
		HeaderWidgets: headerWidgets,
		FooterWidgets: footerWidgets,
	}
	if page.Heading, err = pg.heading(r, RecordLessPageIndex); err != nil {
		return web.Fail(err)
	}
	if page.Resource, err = pg.schemaProp(r); err != nil {
		return web.Fail(err)
	}
	if page.LazyStates, err = pg.lazyStatesProp(r, query, declared.Table.MaxSelectableRecords); err != nil {
		return web.Fail(err)
	}
	page.Records = loadedAfterPage(lazyLoaded, func(context.Context) (schema.Records, error) {
		read, err := rows()
		return read.listing.Records, err
	})
	page.Can = loadedAfterPage(lazyLoaded, func(context.Context) (schema.RecordAbilities, error) {
		read, err := rows()
		return read.can, err
	})
	if !deref(declared.Table.ReadOnly) {
		page.RecordActions = loadedAfterPage(lazyLoaded, func(context.Context) (schema.RecordActionStates, error) {
			read, err := rows()
			return read.recordActions, err
		})
		page.BulkActions = loadedAfterPage(lazyLoaded, func(context.Context) (schema.BulkActionNames, error) {
			read, err := rows()
			return read.bulkActions, err
		})
		page.RecordVersions = loadedAfterPage(lazyLoaded, func(context.Context) (schema.Nullable[schema.RecordVersions], error) {
			read, err := rows()
			if err != nil {
				return schema.Nullable[schema.RecordVersions]{}, err
			}
			return pg.recordVersions(r, read.listing.Rows, hasEditableCells(declared.Table))
		})
	}
	page.FilterIndicators = loadedAfterPage(lazyLoaded, func(context.Context) (map[string][]schema.FilterIndicator, error) {
		read, err := rows()
		return read.listing.FilterIndicators, err
	})
	page.Summaries = loadedAfterPage(lazyLoaded, func(context.Context) (*schema.TableSummaries, error) {
		summarizing, ok := resource.(summarizing)
		if !ok {
			return nil, nil
		}
		read, err := rows()
		if err != nil {
			return nil, err
		}
		return summarizing.summaries(r, query, read.listing)
	})
	page.CanCreate = inertia.Lazy(func(context.Context) (bool, error) { return pg.canCreate(r) })
	if !resource.hasEditPage() {
		// The renderer leads a row that the user may update to its edit page
		// unless the row has a URL of its own.
		page.RecordURLs = loadedAfterPage(lazyLoaded, func(context.Context) (schema.RecordURLs, error) {
			read, err := rows()
			return read.recordURLs, err
		})
	}
	pg.listProps(query, rows, &page, lazyLoaded)
	scrollProps(declared, rows, &page)
	page.SavedViews = pg.savedViewsProp(r, declared.Table)
	if lazyLoaded {
		page.Query = inertia.Defer(func(context.Context) (*schema.TableQuery, error) {
			_, err := rows()
			return &query, err
		})
	} else {
		page.Query = pages.Value(&query)
	}
	if slices.ContainsFunc(declared.Table.Tabs, func(tab schema.TableTab) bool { return tab.BadgeCount != nil && *tab.BadgeCount }) {
		page.TabCounts = inertia.Defer(resource.tabCounts)
	}
	page.Filters = pg.filtersProp(r, declared.Table.Filters)
	if declared.Table.SearchMode == schema.SearchModeEngine {
		page.SearchCapped = loadedAfterPage(lazyLoaded, func(context.Context) (bool, error) {
			read, err := rows()
			return read.listing.SearchCapped, err
		})
	}
	if pg.panel.accounts.IsGuestRead(r) {
		withNulls(&page)
		return pg.panel.accounts.GuestList(page, resource.isSimple())
	}
	if resource.isSimple() {
		page.Simple = new(true)
		page.RecordModal = pg.recordModal(r)
	}
	pg.panel.liveList(r, resource, &page, deref(declared.Table.InfiniteScroll))
	if page.SubNavigation, page.SubNavigationBadges, err = pg.listSubNavigation(r); err != nil {
		return web.Fail(err)
	}
	withNulls(&page)

	return pages.Render(page, widgetProps)
}

// withNulls gives the list null for each prop that it has none of where the
// contract writes null: the tab counts of a table without counted tabs, the
// filters of one without relationship filters, the saved views of a list
// without them, and the record actions, bulk actions and versions of a
// read-only table. It comes once nothing makes a prop live or merged.
func withNulls(page *pages.ResourcesIndex) {
	for _, prop := range []**inertia.Prop{&page.TabCounts, &page.Filters, &page.SavedViews, &page.RecordActions, &page.BulkActions, &page.RecordVersions} {
		*prop = cmp.Or(*prop, pages.Null())
	}
}

// indexRows is what the list's page reads of its records, once for the
// props that send them: the page of records, and what the user may do with
// each, by its route key.
type indexRows struct {
	listing       recordList
	can           schema.RecordAbilities
	recordURLs    schema.RecordURLs
	recordActions schema.RecordActionStates
	bulkActions   schema.BulkActionNames
}

// rows reads the page of records that query asks for, in trace's
// halogen.query span, with what the user may do with each, and the URLs of
// the images that the user may see.
func (pg *resourcePages[U]) rows(r *web.Request, trace trace, query schema.TableQuery) (indexRows, error) {
	listing, err := trace.query(r, func(r *web.Request) (recordList, error) { return pg.resource.listRecords(r, query) })
	if err != nil {
		return indexRows{}, err
	}
	read := indexRows{listing: listing, can: schema.RecordAbilities{}, recordURLs: schema.RecordURLs{}, recordActions: schema.RecordActionStates{}, bulkActions: schema.BulkActionNames{}}
	keys := make([]string, 0, len(listing.Rows))
	for _, row := range listing.Rows {
		key, err := pg.resource.routeKeyOf(row)
		if err != nil {
			return indexRows{}, err
		}
		keys = append(keys, key)
		if read.can[key], err = pg.abilities(r, row); err != nil {
			return indexRows{}, err
		}
		if !pg.resource.hasEditPage() && slices.Contains(read.can[key], schema.RecordAbilityUpdate) {
			if read.recordURLs[key], err = pg.viewURL(r, read.can[key], key); err != nil {
				return indexRows{}, err
			}
		}
		if pg.panel.accounts.IsGuestRead(r) {
			continue
		}
		if read.recordActions[key], err = pg.actionStates(r, pg.placed(placeRecord), row); err != nil {
			return indexRows{}, err
		}
		if read.bulkActions[key], err = pg.bulkNames(r, row); err != nil {
			return indexRows{}, err
		}
	}
	if err := pg.labelCells(r, listing.Records); err != nil {
		return indexRows{}, err
	}
	if rows := recordRows(listing.Records); len(rows) == len(keys) {
		if err := pg.addedValues(r, rows, keys); err != nil {
			return indexRows{}, err
		}
	}
	if err := pg.imageURLs(r, &read.listing.Records, read.can); err != nil {
		return indexRows{}, err
	}
	if lazy, ok := pg.resource.(lazyColumns); ok {
		names, err := lazy.lazyColumns(r)
		if err != nil {
			return indexRows{}, err
		}
		withoutLazy(read.listing.Records, names)
	}

	return read, nil
}

// filtersProp returns the list's filters with the first options of each
// relationship filter that loads them with the page, within the related
// resource's scope, and nil for a table without a relationship filter,
// whose filters the resource prop holds. A filter whose related records the
// user may not list offers none; one with more than its page holds searches
// them as the user types, starting from the first ones.
func (pg *resourcePages[U]) filtersProp(r *web.Request, filters []schema.Filter) *inertia.Prop {
	if !slices.ContainsFunc(filters, func(filter schema.Filter) bool { return filter.Props["relationship"] != nil }) {
		return nil
	}

	return inertia.Lazy(func(ctx context.Context) ([]schema.Filter, error) {
		filled := make([]schema.Filter, len(filters))
		for i, filter := range filters {
			filled[i] = filter
			related, ok := pg.resource.filterRelated(filter.Name)
			if !ok || !pg.resource.filterPreloads(filter.Name) {
				continue
			}
			query := optionsQuery{Limit: optionsLimit + 1}
			resource, err := pg.related(r, related)
			if isForbidden(err) {
				continue
			}
			if err != nil {
				return nil, err
			}
			query.Related = resource
			found, err := pg.resource.filterOptions(ctx, filter.Name, query)
			if err != nil {
				return nil, err
			}
			filled[i] = withOptions(filter, found)
		}
		return filled, nil
	})
}

// withOptions returns filter with found, a relationship filter's first
// options, as its options, labels by value, the first optionsLimit of them,
// and searchable when more follow.
func withOptions(filter schema.Filter, found []schema.SelectOption) schema.Filter {
	props := maps.Clone(filter.Props)
	if len(found) > optionsLimit {
		found = found[:optionsLimit]
		props["searchable"] = jsontext.Value("true")
	}
	labels := jsontext.Value("{")
	for i, option := range found {
		if i > 0 {
			labels = append(labels, ',')
		}
		value, _ := json.Marshal(option.Value)
		label, _ := json.Marshal(option.Label)
		labels = append(append(append(labels, value...), ':'), label...)
	}
	props["options"] = append(labels, '}')
	filter.Props = props

	return filter
}

// isForbidden reports whether err answers 403.
func isForbidden(err error) bool {
	var status interface{ StatusCode() int }

	return errors.As(err, &status) && status.StatusCode() == http.StatusForbidden
}

// modal answers GET {resource}/{key}/action-modal?action={name} with what the
// modal of the record action that action names shows of the record whose
// route key is key, as the modal reads it while it opens, under the run's
// authorization: a refusal is a 403 with its message and an unknown action or
// record a 404. A footer action's name follows its parent's, as
// publish.schedule-post, and its modal starts from the parent's input that
// input sends as JSON, which the parent's rules validate. The answer is never
// cached.
func (pg *resourcePages[U]) modal(r *web.Request) *web.Response {
	return pg.modalOn(r, r.PathValue("record"))
}

// modalOn answers modal for the record whose route key is key.
func (pg *resourcePages[U]) modalOn(r *web.Request, key string) *web.Response {
	modal, err := pg.modalOf(r, key)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(modal).WithHeader("Cache-Control", "no-store")
}

// relationModal answers GET {record}/relations/{relation}/{key}/action-modal
// as modal does, for a row action of the manager of relation, bound to the
// record as its run binds it, on the related record whose route key is key.
func (pg *resourcePages[U]) relationModal(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}

	return mp.modalOn(r, r.PathValue("related"))
}

// modalOf returns what modal answers of the record whose route key is key.
func (pg *resourcePages[U]) modalOf(r *web.Request, key string) (schema.ActionModal, error) {
	action, ok := pg.recordAction(r.URL.Query().Get("action"))
	if !ok {
		return schema.ActionModal{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	record, err := pg.resource.find(r, key)
	if err != nil {
		return schema.ActionModal{}, err
	}
	if err := pg.offers(r, action, record); err != nil {
		return schema.ActionModal{}, err
	}
	var modal schema.ActionModal
	switch {
	case action.Parent != nil:
		modal, err = pg.footerModal(r, action, record)
	case action.Modal != nil:
		modal, err = action.Modal(r, record)
	}
	if err == nil && len(modal.Fill) > 0 {
		modal.OptionLabels, err = pg.modalLabels(r, action, modal.Fill)
	}
	if err != nil {
		return modal, err
	}
	if action.Content != nil {
		if modal.Content, err = modalContent(r, action.Content, record); err != nil {
			return modal, err
		}
	}
	if action.Parent == nil && len(action.Footers) > 0 {
		modal.FooterActions, err = pg.footerStates(r, action, record)
	}

	return modal, err
}

// recordModal returns the prop of a simple resource's modal: blank for a
// create, or the record that it edits.
func (pg *resourcePages[U]) recordModal(r *web.Request) *inertia.Prop {
	values := r.URL.Query()
	key, edits := values.Get("edit"), values.Has("edit")
	modal := func(context.Context) (schema.RecordModal, error) {
		blank := schema.RecordModal{OptionLabels: schema.OptionLabels{}, FileURLs: schema.FileURLs{}}
		if !edits {
			return blank, pg.resource.authorizeCreate(r)
		}
		record, err := pg.resource.find(r, key)
		if err != nil {
			return blank, err
		}
		if err := pg.resource.authorize(r, schema.RecordAbilityUpdate, record); err != nil {
			return blank, err
		}
		attributes, err := pg.resource.attributes(r, record)
		if err != nil {
			return blank, err
		}
		blank.Record = &attributes
		if blank.LockedForm, err = pg.resource.lockedForm(r, record); err != nil {
			return blank, err
		}
		blank.OptionLabels, err = pg.optionLabels(r, record)
		if err != nil {
			return blank, err
		}
		canView, err := isAllowed(pg.resource.authorize(r, schema.RecordAbilityView, record))
		if err != nil {
			return blank, err
		}
		blank.FileURLs, err = pg.fileURLs(r, attributes, canView)

		return blank, err
	}
	if edits || values.Has("create") {
		return inertia.Lazy(modal)
	}

	return inertia.Optional(modal)
}

// create answers the resource's create page, which a simple resource has
// none of. Its URL's fill[...] starts the form with values, by column, as
// fill[post_id]=12 or fill[tags][]=3.
func (pg *resourcePages[U]) create(r *web.Request) *web.Response {
	if pg.resource.isSimple() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if _, err := pg.writes(r, nil, ""); err != nil {
		return web.Fail(err)
	}
	declared, err := pg.resource.declaredFor(r)
	if err != nil {
		return web.Fail(err)
	}
	if filling, ok := pg.resource.(formFilling); ok {
		if declared.Form, err = filling.fillForm(r, declared.Form, fillOf(r.URL.Query())); err != nil {
			return web.Fail(err)
		}
	}
	resourceProp, err := pg.panel.onceSchema(declared)
	if err != nil {
		return web.Fail(err)
	}
	formActions, err := pg.formActionStates(r, schema.OperationCreate, nil)
	if err != nil {
		return web.Fail(err)
	}
	headerActions, err := actionSchema(r, pg.placed(placeCreateHeader))
	if err != nil {
		return web.Fail(err)
	}
	actionStates, err := pg.recordLessStates(r, placeCreateHeader)
	if err != nil {
		return web.Fail(err)
	}

	page := pages.ResourcesCreate{
		Resource:      resourceProp,
		ActionStates:  actionStates,
		FormActions:   formActions,
		HeaderActions: headerActions,
		OptionLabels:  schema.OptionLabels{},
	}
	if page.Heading, err = pg.heading(r, RecordLessPageCreate); err != nil {
		return web.Fail(err)
	}
	return inertia.RenderPage(page)
}

// formFilling is a resource whose create page starts its form with the
// values that its URL's fill[...] sets.
type formFilling interface {
	fillForm(ctx context.Context, form schema.Form, fill map[string]any) (schema.Form, error)
}

// fillOf returns the values that query sets under fill, by column: a
// fill[column] is a text, and a repeated fill[column][] a list of texts.
func fillOf(query url.Values) map[string]any {
	fill := map[string]any{}
	for key, values := range query {
		name, ok := strings.CutPrefix(key, "fill[")
		if !ok || len(values) == 0 {
			continue
		}
		if column, ok := strings.CutSuffix(name, "][]"); ok {
			fill[column] = values
		} else if column, ok := strings.CutSuffix(name, "]"); ok {
			fill[column] = values[len(values)-1]
		}
	}

	return fill
}

// store creates a record from the form, with the created toast, and goes to
// the page that the resource or the panel sends a created record to, back
// to the create page for "Create & create another", whose query string
// holds _another=1, or back to the list of a simple resource.
func (pg *resourcePages[U]) store(r *web.Request) *web.Response {
	trace := newTrace(pg.resource, "store")
	var writes anyResource
	err := trace.authorize(r, func(r *web.Request) (err error) {
		writes, err = pg.writes(r, nil, "")
		return err
	})
	if err != nil {
		return pg.failed(r, err)
	}
	if _, ok := precognitionOf(r); ok {
		return validateOnly(r, func(r *web.Request) error {
			_, err := writes.store(r)
			return err
		})
	}
	var record any
	err = trace.write(r, func(r *web.Request) error {
		return pg.transaction(r, func(r *web.Request) error {
			record, err = writes.store(r)
			return err
		})
	})
	if err != nil {
		return pg.failed(r, err)
	}
	if err := pg.savedToast(r, record, true); err != nil {
		return web.Fail(err)
	}
	switch another, _ := strconv.ParseBool(r.URL.Query().Get("_another")); {
	case pg.resource.isSimple():
		return web.Back()
	case another:
		return pg.redirect(r, "create", "")
	}

	return pg.savedRedirect(r, record, true, false)
}

// show answers a record's View page, which shows its form read-only. What
// the header's actions are on the record and the labels of its selects'
// records are lazy props, which a partial reload that asks for neither, such
// as a widget's or a relation manager's, leaves unread.
func (pg *resourcePages[U]) show(r *web.Request) *web.Response {
	trace := newTrace(pg.resource, "view")
	record, err := pg.find(r, trace)
	if err != nil {
		return web.Fail(err)
	}
	if err := trace.authorize(r, func(r *web.Request) error { return pg.resource.authorize(r, schema.RecordAbilityView, record) }); err != nil {
		return web.Fail(err)
	}
	if err := pg.panel.enterRecord(r, pg.resource, record); err != nil {
		return web.Fail(err)
	}
	attributes, err := pg.resource.attributes(r, record)
	if err != nil {
		return web.Fail(err)
	}
	if pg.panel.accounts.IsGuestRead(r) {
		return pg.panel.accounts.GuestView(r, record, attributes, pg.viewEntries, pg.guestForm)
	}
	resourceProp, err := pg.schemaProp(r)
	if err != nil {
		return web.Fail(err)
	}
	tabs, keyed, managerBadges, err := pg.managerProps(r, record, recordView)
	if err != nil {
		return web.Fail(err)
	}
	headerWidgets, footerWidgets, widgetProps, err := pg.widgets(r, widgets.PageView, nil)
	if err != nil {
		return web.Fail(err)
	}
	maps.Copy(keyed, widgetProps)
	page := pages.ResourcesView{
		Record:                   attributes,
		CanView:                  true,
		EntryURLs:                map[string]string{},
		HeaderWidgets:            headerWidgets,
		FooterWidgets:            footerWidgets,
		RelationManagers:         tabs,
		RelationManagersCombined: pg.isCombined(),
		RelationManagerBadges:    managerBadges,
		Resource:                 resourceProp,
		ActionStates: inertia.Lazy(func(context.Context) (map[string]schema.RecordActionState, error) {
			return pg.actionStates(r, pg.placed(placeViewHeader), record)
		}),
		HeaderActions: inertia.Lazy(func(ctx context.Context) ([]schema.ActionItem, error) {
			return actionSchema(ctx, pg.placed(placeViewHeader))
		}),
		OptionLabels: inertia.Lazy(func(context.Context) (schema.OptionLabels, error) { return pg.optionLabels(r, record) }),
		FileURLs: inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
			return pg.fileURLs(ctx, attributes, true)
		}),
	}
	if page.Heading, err = pg.recordHeading(r, schema.OperationView, record); err != nil {
		return web.Fail(err)
	}
	if err := pg.viewEntries(r, record, &page); err != nil {
		return web.Fail(err)
	}
	if page.SubNavigation, page.SubNavigationBadges, err = pg.pageSubNavigation(r, record, "view"); err != nil {
		return web.Fail(err)
	}
	if page.Discussion, err = pg.panel.recordPageDiscussion(r, pg.resource, record); err != nil {
		return web.Fail(err)
	}

	return pg.viewWithActivity(r, record, page, keyed)
}

// edit answers a record's edit page, which a simple resource has none of.
// What the header's and the form's actions are on the record, whether the
// user may view it, the labels of its selects' records and its files' URLs
// are lazy props, which a partial reload that asks for none of them leaves
// unread.
func (pg *resourcePages[U]) edit(r *web.Request) *web.Response {
	if pg.resource.isSimple() || !pg.resource.hasEditPage() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	trace := newTrace(pg.resource, "edit")
	record, err := pg.find(r, trace)
	if err != nil {
		return web.Fail(err)
	}
	if err := trace.authorize(r, func(r *web.Request) error {
		_, err := pg.writes(r, record, schema.RecordAbilityUpdate)
		return err
	}); err != nil {
		return web.Fail(err)
	}
	if err := pg.panel.enterRecord(r, pg.resource, record); err != nil {
		return web.Fail(err)
	}
	attributes, err := pg.resource.attributes(r, record)
	if err != nil {
		return web.Fail(err)
	}
	resourceProp, err := pg.recordSchemaProp(r, record)
	if err != nil {
		return web.Fail(err)
	}
	tabs, keyed, managerBadges, err := pg.managerProps(r, record, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	headerWidgets, footerWidgets, widgetProps, err := pg.widgets(r, widgets.PageEdit, nil)
	if err != nil {
		return web.Fail(err)
	}
	maps.Copy(keyed, widgetProps)
	entryURLs := map[string]string{}
	if err := pg.formEntries(r, record, schema.OperationEdit, attributes, entryURLs); err != nil {
		return web.Fail(err)
	}
	canView := sync.OnceValues(func() (bool, error) {
		return isAllowed(pg.resource.authorize(r, schema.RecordAbilityView, record))
	})
	page := pages.ResourcesEdit{
		Record:                   pages.Value(attributes),
		EntryURLs:                entryURLs,
		HeaderWidgets:            headerWidgets,
		FooterWidgets:            footerWidgets,
		RelationManagers:         tabs,
		RelationManagersCombined: pg.isCombined(),
		RelationManagerBadges:    managerBadges,
		Resource:                 resourceProp,
		ActionStates: inertia.Lazy(func(context.Context) (map[string]schema.RecordActionState, error) {
			return pg.actionStates(r, pg.placed(placeEditHeader), record)
		}),
		FormActions: inertia.Lazy(func(context.Context) (map[string]schema.RecordActionState, error) {
			return pg.formActionStates(r, schema.OperationEdit, record)
		}),
		HeaderActions: inertia.Lazy(func(ctx context.Context) ([]schema.ActionItem, error) {
			return actionSchema(ctx, pg.placed(placeEditHeader))
		}),
		CanView:      inertia.Lazy(func(context.Context) (bool, error) { return canView() }),
		OptionLabels: inertia.Lazy(func(context.Context) (schema.OptionLabels, error) { return pg.optionLabels(r, record) }),
		FileURLs: inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
			viewer, err := canView()
			if err != nil {
				return nil, err
			}
			return pg.fileURLs(ctx, attributes, viewer)
		}),
	}
	if page.SubNavigation, page.SubNavigationBadges, err = pg.pageSubNavigation(r, record, "edit"); err != nil {
		return web.Fail(err)
	}
	if page.Heading, err = pg.recordHeading(r, schema.OperationEdit, record); err != nil {
		return web.Fail(err)
	}
	live, presence, err := pg.panel.liveRecord(r, pg.resource, record, attributes)
	if err != nil {
		return web.Fail(err)
	}
	if live != nil {
		page.Record, page.Presence = live, schema.NewNullable(presence)
	}
	if page.Discussion, err = pg.panel.recordPageDiscussion(r, pg.resource, record); err != nil {
		return web.Fail(err)
	}

	return pages.Render(page, keyed)
}

// find reads the record that the route names, within the resource's scope,
// in trace's halogen.query span.
func (pg *resourcePages[U]) find(r *web.Request, trace trace) (any, error) {
	return trace.query(r, func(r *web.Request) (any, error) { return pg.resource.find(r, r.PathValue("record")) })
}

// optionLabels returns the labels of the records that record's
// relationship selects hold, which its form preloads, for a resource whose
// selects load their options.
func (pg *resourcePages[U]) optionLabels(r *web.Request, record any) (schema.OptionLabels, error) {
	return pg.resource.optionLabels(r, record)
}

// update writes the form to its record, with the saved toast, and goes to
// the page that the resource or the panel sends a saved record to, at its
// route key as the save leaves it, or back to the list of a simple resource.
// A section's save, whose query string holds _section=1, validates and
// writes the fields of its input alone, and stays on the edit page. The
// edit page's own save of a resource that autosaves, _autosave=1, stays on
// the edit page with no toast, since the form's bar says that it saved. A
// save that another save overtook writes nothing, and goes back to its page
// with the conflict flash, which the form merges, and no toast.
func (pg *resourcePages[U]) update(r *web.Request) *web.Response {
	if !pg.resource.hasEditPage() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	trace := newTrace(pg.resource, "update")
	record, err := pg.find(r, trace)
	if err != nil {
		return pg.failed(r, err)
	}
	var writes anyResource
	err = trace.authorize(r, func(r *web.Request) (err error) {
		writes, err = pg.writes(r, record, schema.RecordAbilityUpdate)
		return err
	})
	if err != nil {
		return pg.failed(r, err)
	}
	section, _ := strconv.ParseBool(r.URL.Query().Get("_section"))
	if section {
		r = r.WithContext(context.WithValue(r.Context(), sectionKey{}, true))
	}
	if _, ok := precognitionOf(r); ok {
		return validateOnly(r, func(r *web.Request) error { return writes.update(r, record) })
	}
	ctx, attached := upload.WithAttached(r.Context())
	r = r.WithContext(ctx)
	err = trace.write(pg.withEditWrite(r), func(r *web.Request) error {
		return pg.transaction(r, func(r *web.Request) error { return writes.update(r, record) })
	})
	if conflict, ok := errors.AsType[*ConflictError](err); ok {
		inertia.Flash(r, "conflict", conflict.Conflict)
		return web.Back()
	}
	if err != nil {
		return pg.failed(r, err)
	}
	pg.panel.settleAttachments(r, pg.resource.Labels().Slug, attached)
	autosave, _ := strconv.ParseBool(r.URL.Query().Get("_autosave"))
	if !autosave {
		if err := pg.savedToast(r, record, false); err != nil {
			return web.Fail(err)
		}
	}
	if pg.resource.isSimple() {
		return web.Back()
	}

	return pg.savedRedirect(r, record, false, section || autosave)
}

// sectionKey is the context key of a section's save, which writes the
// fields of its input alone.
type sectionKey struct{}

// savesSection reports whether the request on ctx saves a section alone.
func savesSection(ctx context.Context) bool {
	alone, _ := ctx.Value(sectionKey{}).(bool)

	return alone
}

// validateOnly answers a precognitive write, which write validates and
// stops once the input is valid.
func validateOnly(r *web.Request, write func(r *web.Request) error) *web.Response {
	return precognitive(write(r))
}

// failed answers a write that failed: invalid input as the framework answers
// it, and any other failure, such as a denial, a record that no longer
// exists or a server's error, as the panel's failure, by going back with a
// toast that says nothing was saved rather than leaving the page for an
// error page. A precognitive request, which no page follows, gets the
// failure as it is.
func (pg *resourcePages[U]) failed(r *web.Request, err error) *web.Response {
	_, precognitive := precognitionOf(r)
	tooMany, throttled := errors.AsType[*rate.TooManyAttemptsError](err)
	switch {
	case web.StatusOf(err) == http.StatusUnprocessableEntity || precognitive:
		return web.Fail(err)
	case throttled:
		seconds := strconv.FormatInt(int64(max((tooMany.RetryAfter+time.Second-1)/time.Second, 1)), 10)
		NewNotification(pg.panel.trans(r, "actions.throttled.title", nil)).
			Body(pg.panel.trans(r, "actions.throttled.body", map[string]string{"seconds": seconds})).
			Status(schema.StatusDanger).
			send(r)
		return web.Back()
	}

	return pg.panel.failure(r, err)
}

// transaction runs write in a database transaction in a panel with database
// transactions, unless the resource opts out of them, or else as it is.
func (pg *resourcePages[U]) transaction(r *web.Request, write func(r *web.Request) error) error {
	transactions := pg.panel.databaseTransactions
	// A page's action runs through pages of no resource.
	if pg.resource != nil {
		transactions = pg.resource.databaseTransactions(transactions)
	}
	if !transactions {
		return write(r)
	}

	return upload.InWriteTransaction(r, func(ctx context.Context) error { return write(r.WithContext(ctx)) })
}

// schemaProp returns the resource's schema as the user sees it as a once
// prop, which the browser keeps from page to page under a key that changes
// with the schema: the list, the create and the record pages send the same
// schema, so a visit between them sends it once, and a user whose access
// changes gets the new one.
func (pg *resourcePages[U]) schemaProp(r *web.Request) (*inertia.Prop, error) {
	declared, err := pg.declared(r)
	if err != nil {
		return nil, err
	}

	return pg.panel.onceSchema(declared)
}

// declared returns the resource's schema for the request, whose
// breadcrumbs start with its cluster's.
func (pg *resourcePages[U]) declared(r *web.Request) (schema.Resource, error) {
	declared, err := pg.resource.declaredFor(r)
	if c := clusterOf(pg.resource); c != nil && err == nil {
		declared.Breadcrumbs = append([]schema.Breadcrumb{c.crumb(r, pg.panel.base(r))}, declared.Breadcrumbs...)
	}

	return declared, err
}

// listSubNavigation returns the sub-navigation of the resource's list, a
// nested resource's parent record's or its cluster's, and the prop of its
// badges, or nil.
func (pg *resourcePages[U]) listSubNavigation(r *web.Request) ([]schema.SubNavigationItem, *inertia.Prop, error) {
	if resource, record, key, slug := pg.resource.parentRecord(); resource != nil {
		owner := &resourcePages[U]{panel: pg.panel, resource: resource}
		return owner.recordNavigation(r, record, key, slug)
	}
	c := clusterOf(pg.resource)
	if c == nil {
		return nil, nil, nil
	}

	return pg.panel.clusterProps(r, c, pg.resource.Labels().Slug)
}

// pageSubNavigation returns the sub-navigation of record's page at active,
// view or edit, the record's or its resource's cluster's, and the prop of
// its badges, or nil.
func (pg *resourcePages[U]) pageSubNavigation(r *web.Request, record any, active string) ([]schema.SubNavigationItem, *inertia.Prop, error) {
	if len(pg.resource.subPages()) > 0 {
		key, err := pg.resource.routeKeyOf(record)
		if err != nil {
			return nil, nil, err
		}
		return pg.recordNavigation(r, record, key, active)
	}
	c := clusterOf(pg.resource)
	if c == nil {
		return nil, nil, nil
	}

	return pg.panel.clusterProps(r, c, pg.resource.Labels().Slug)
}

// recordSchemaProp returns the edit page's schema prop: the resource's
// schema, with the form that locks record when FormLockedFunc or its form's
// DisabledWhen locks it.
func (pg *resourcePages[U]) recordSchemaProp(r *web.Request, record any) (*inertia.Prop, error) {
	declared, err := pg.declared(r)
	if err != nil {
		return nil, err
	}
	locked, err := pg.resource.lockedForm(r, record)
	if err != nil {
		return nil, err
	}
	if locked != nil {
		declared.Form = *locked
	}

	return pg.panel.onceSchema(declared)
}

// onceSchema returns declared as a once prop under a key that changes with
// it, with the table of a panel that broadcasts live.
func (p *Panel[U]) onceSchema(declared schema.Resource) (*inertia.Prop, error) {
	p.broadcasting.liveTable(&declared.Table)
	encoded, err := json.Marshal(declared, json.Deterministic(true))
	if err != nil {
		return nil, err
	}

	return inertia.Once(declared).As("halogen.schema." + declared.Slug + "." + bundle.ContentHash(encoded)), nil
}

// writes returns the resource, whose writes the user may do ability with
// record, or create a record when record is nil: a 404 for pages of no
// resource, and the policy's own denial, its status and message kept, for
// a user whom it denies.
func (pg *resourcePages[U]) writes(r *web.Request, record any, ability schema.RecordAbility) (anyResource, error) {
	switch {
	case pg.resource == nil:
		return nil, auth.DenyAsNotFound()
	case record == nil:
		return pg.resource, pg.resource.authorizeCreate(r)
	}

	return pg.resource, pg.resource.authorize(r, ability, record)
}

// canCreate reports whether the user may create a record.
func (pg *resourcePages[U]) canCreate(r *web.Request) (bool, error) {
	return isAllowed(pg.resource.authorizeCreate(r))
}

// abilities returns what the user may do with record in the list: view,
// update and delete it.
func (pg *resourcePages[U]) abilities(r *web.Request, record any) ([]schema.RecordAbility, error) {
	abilities := []schema.RecordAbility{}
	for _, ability := range []schema.RecordAbility{schema.RecordAbilityView, schema.RecordAbilityUpdate, schema.RecordAbilityDelete} {
		allowed, err := isAllowed(pg.resource.authorize(r, ability, record))
		if err != nil {
			return nil, err
		}
		if allowed {
			abilities = append(abilities, ability)
		}
	}

	return abilities, nil
}

// viewURL returns the URL of the View page of the record whose route key is
// key, when can holds view, or nil for a row that leads nowhere.
func (pg *resourcePages[U]) viewURL(r *web.Request, can []schema.RecordAbility, key string) (*string, error) {
	if !slices.Contains(can, schema.RecordAbilityView) {
		return nil, nil
	}
	location, err := pageURL(r, pg.resource, "show", key)
	if err != nil {
		return nil, err
	}

	return &location, nil
}

// recordVersions supplies versions for editable cells and actions that check them.
func (pg *resourcePages[U]) recordVersions(r *web.Request, rows []any, editable bool) (schema.Nullable[schema.RecordVersions], error) {
	locks, ok := pg.resource.(recordLocks)
	if !ok || !editable && !slices.ContainsFunc(bind.Actions(pg.placed(placeToolbar)), requiresVersion) {
		return schema.Nullable[schema.RecordVersions]{}, nil
	}
	versions := schema.RecordVersions{}
	for _, row := range rows {
		key, err := pg.resource.routeKeyOf(row)
		if err != nil {
			return schema.Nullable[schema.RecordVersions]{}, err
		}
		if versions[key], err = locks.recordVersion(r, row); err != nil {
			return schema.Nullable[schema.RecordVersions]{}, err
		}
	}

	return schema.NewNullable(versions), nil
}

// savingHooks is a resource whose hooks choose the toast of a create or a
// save and the page it goes to, and whose records have a title.
type savingHooks interface {
	savedToast(ctx context.Context, record any, created bool) (*Notification, bool, error)
	savedPage(record any, created bool) (RedirectPage, bool)
	recordTitle(record any) (string, error)
}

// savedToast sends the toast of record once it is created, or else saved:
// the one that the resource's hook gives, or else the panel's, which names
// the model, with the record's title and a link to its View page when the
// user may view it.
func (pg *resourcePages[U]) savedToast(r *web.Request, record any, created bool) error {
	hooks, _ := pg.resource.(savingHooks)
	if hooks != nil {
		toast, ok, err := hooks.savedToast(r, record, created)
		if ok || err != nil {
			if toast != nil && err == nil {
				err = toast.Send(r)
			}
			return err
		}
	}
	message := "resources.notifications.saved"
	if created {
		message = "resources.notifications.created"
	}
	labels := pg.resource.Labels().In(r)
	toast := NewNotification(upperFirst(pg.panel.trans(r, message, map[string]string{"label": labels.ModelLabel}))).Status(schema.StatusSuccess)
	if hooks != nil {
		title, err := hooks.recordTitle(record)
		if err != nil {
			return err
		}
		if title != "" {
			toast.Body(title)
		}
	}
	canView, err := isAllowed(pg.resource.authorize(r, schema.RecordAbilityView, record))
	if err != nil {
		return err
	}
	if canView {
		key, err := pg.resource.routeKeyOf(record)
		if err != nil {
			return err
		}
		location, err := pageURL(r, pg.resource, "show", key)
		if err != nil {
			return err
		}
		toast.Actions(NewNotificationAction(pg.panel.trans(r, "actions.view", nil)).URL(location))
	}
	toast.send(r)

	return nil
}

// savedRedirect goes to the page of record, once it is created, or else
// saved, that the resource's hook gives, or else the panel's: the edit page
// for a section's save. A record page that the user may not open falls back
// to the edit page, then the View page, then the list.
func (pg *resourcePages[U]) savedRedirect(r *web.Request, record any, created, section bool) *web.Response {
	page := pg.panel.editPageRedirect
	if created {
		page = pg.panel.createPageRedirect
	}
	if hooks, ok := pg.resource.(savingHooks); ok {
		if hooked, ok := hooks.savedPage(record, created); ok {
			page = hooked
		}
	}
	if section {
		page = RedirectPageEdit
	}
	canView, err := isAllowed(pg.resource.authorize(r, schema.RecordAbilityView, record))
	if err != nil {
		return web.Fail(err)
	}
	canUpdate, err := isAllowed(pg.resource.authorize(r, schema.RecordAbilityUpdate, record))
	if err != nil {
		return web.Fail(err)
	}
	verb := savedRoute(page, canView, canUpdate && pg.resource.hasEditPage())
	if verb == "index" {
		return pg.redirect(r, verb, "")
	}
	key, err := pg.resource.routeKeyOf(record)
	if err != nil {
		return web.Fail(err)
	}

	return pg.redirect(r, verb, key)
}

// redirect goes to the resource's page verb, of the record whose route key
// is key, as pageURL gives it.
func (pg *resourcePages[U]) redirect(r *web.Request, verb, key string) *web.Response {
	location, err := pageURL(r, pg.resource, verb, key)
	if err != nil {
		return web.Fail(err)
	}

	return web.Redirect(location)
}

// routeName returns the name of the resource's route verb.
func (pg *resourcePages[U]) routeName(verb string) string {
	name, _, _ := routeOf(pg.resource)

	return pg.panel.routeName(name, verb)
}

// routeParams returns params, the parameters of a route of the resource,
// after the tenant's and a nested resource's parent record's.
func (pg *resourcePages[U]) routeParams(ctx context.Context, params ...any) []any {
	_, before, _ := routeOf(pg.resource)

	return routeParams(ctx, append(before, params...)...)
}

// savedRoute returns the route verb of the page that page names for a saved
// record that the user may view or update as canView and canUpdate say.
func savedRoute(page RedirectPage, canView, canUpdate bool) string {
	switch {
	case page == RedirectPageIndex:
		return "index"
	case page == RedirectPageView && canView:
		return "show"
	case canUpdate:
		return "edit"
	case canView:
		return "show"
	}

	return "index"
}

// isAllowed reports whether an authorization check allows, for what a page
// shows: a denial is false, and any other error the check's failure.
func isAllowed(err error) (bool, error) {
	var denial *auth.Denial
	if errors.As(err, &denial) {
		return false, nil
	}

	return err == nil, err
}

// upperFirst returns text with its first letter in upper case, as a toast's
// title starts.
func upperFirst(text string) string {
	first, size := utf8.DecodeRuneInString(text)

	return string(unicode.ToUpper(first)) + text[size:]
}
