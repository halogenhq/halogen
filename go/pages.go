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

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

type resourcePages struct {
	panel    *panel
	resource *resource
	// Nil for a resource's own pages.
	manager *relationManager
	// The record that the manager shows on.
	managedBy managerOwner
	// Whether the manager shows on its owner's View page, which its built-in writes leave alone.
	readOnly bool
	// Nil but while a page is read.
	decisions *recordDecisions
	// Whether a run's outcomes name only the records that the user may view, as what a program reads does.
	namesViewed bool
}

// The records are lazy props over one read, so a partial reload of a badge or a widget reads no record.
func (pg *resourcePages) index(r *web.Request) *web.Response {
	resource := pg.resource
	trace := newTrace(resource, "index")
	if err := trace.authorize(r, func(r *web.Request) error { return resource.authorizeViewAny(r) }); err != nil {
		return web.Fail(err)
	}
	seen, err := resource.tableFor(r)
	if err != nil {
		return web.Fail(err)
	}
	table := seen.settings
	view, err := pg.defaultView(r, table)
	if err != nil {
		return web.Fail(err)
	}
	if view != nil {
		return view
	}
	query, err := resource.tableQuery(r)
	if err != nil {
		return web.Fail(err)
	}
	pg.panel.enterPage(r, schema.PageComponentResourcesIndex)
	query = pg.panel.accounts.GuestQuery(r, query, table)
	lazyLoaded := optional.Value(table.LazyLoaded)
	read := query
	if optional.Value(table.ClientSide) {
		// The browser searches the records of a client-side table's page itself.
		read.Search, read.SearchColumns = nil, nil
	}
	rows := sync.OnceValues(func() (indexRows, error) { return pg.rows(r, read) })
	// The list's states hold its toolbar's too, which run on no record. A read-only table has no toolbar.
	shown := []actionPlace{placeIndexHeader, placeToolbar}
	if seen.readOnly {
		shown = shown[:1]
	}
	headerStates, err := pg.recordLessStates(r, shown...)
	if err != nil {
		return web.Fail(err)
	}
	headerActions, err := headerSchema(r, pg.placed(placeIndexHeader), headerStates)
	if err != nil {
		return web.Fail(err)
	}
	headerWidgets, footerWidgets, widgetProps, err := pg.widgets(r, widgets.PageIndex, &query)
	if err != nil {
		return web.Fail(err)
	}
	page := pages.ResourcesIndex{
		Resource:      pg.schemaProp(r),
		ActionBadges:  actionBadges(r, slices.Concat(pg.placed(placeIndexHeader), pg.placed(placeToolbar)), headerStates),
		ActionStates:  headerStates,
		HeaderActions: headerActions,
		HeaderWidgets: headerWidgets,
		FooterWidgets: footerWidgets,
	}
	if page.Heading, err = pg.heading(r, RecordLessPageIndex); err != nil {
		return web.Fail(err)
	}
	if page.LazyStates, err = pg.lazyStatesProp(r, read, table.MaxSelectableRecords); err != nil {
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
	if !seen.readOnly {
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
			moves, err := resource.movesInTree(r)
			if err != nil {
				return schema.Nullable[schema.RecordVersions]{}, err
			}
			return pg.recordVersions(r, read.listing.Rows, read.bulkActions, moves || hasEditableCells(table))
		})
	}
	if hasFilterForms(seen.list) {
		page.FilterForms = loadedAfterPage(lazyLoaded, func(context.Context) (map[string]schema.FilterForm, error) {
			read, err := rows()
			return read.listing.FilterForms, err
		})
	}
	page.FilterIndicators = loadedAfterPage(lazyLoaded, func(context.Context) (map[string][]schema.FilterIndicator, error) {
		read, err := rows()
		return read.listing.FilterIndicators, err
	})
	// The browser sums up a client-side table's records, which it searches.
	if summarizes(table) && !optional.Value(table.ClientSide) {
		page.PageSummaries = loadedAfterPage(lazyLoaded, func(ctx context.Context) (schema.Nullable[schema.ColumnSummaries], error) {
			read, err := rows()
			if err != nil {
				return schema.Nullable[schema.ColumnSummaries]{}, err
			}
			return nullableSummaries(pg.resource.pageSummaries(ctx, query, read.listing))
		})
		// A request of its own, so that neither the rows nor the tabs' counts wait for an aggregate of
		// every matching record.
		page.AllSummaries = inertia.Defer(func(ctx context.Context) (schema.Nullable[schema.ColumnSummaries], error) {
			return nullableSummaries(pg.resource.allSummaries(r.WithContext(ctx), query))
		}, "summaries")
	}
	page.CanCreate = inertia.Lazy(func(context.Context) (bool, error) { return pg.canCreate(r) })
	if resource.resolved.list.RecordURL != nil || !resource.hasEditPage() {
		// The renderer leads a row that the user may update to its edit page
		// unless the row has a URL of its own.
		page.RecordURLs = loadedAfterPage(lazyLoaded, func(context.Context) (schema.RecordURLs, error) {
			read, err := rows()
			return read.recordURLs, err
		})
	}
	pg.listProps(table, query, rows, &page, lazyLoaded)
	page.RecordIconNodes = loadedAfterPage(lazyLoaded, func(context.Context) (schema.IconNodes, error) {
		read, err := rows()
		return recordIconNodes(read.listing.CellIcons, read.recordActions), err
	})
	scrollProps(table, resource.routeKeyName(), rows, &page)
	page.SavedViews = pg.savedViewsProp(r, table)
	if lazyLoaded {
		page.Query = inertia.Defer(func(context.Context) (*schema.TableQuery, error) {
			_, err := rows()
			return &query, err
		})
	} else {
		page.Query = pages.Value(&query)
	}
	if slices.ContainsFunc(table.Tabs, func(tab schema.TableTab) bool { return tab.BadgeCount != nil && *tab.BadgeCount }) {
		page.TabCounts = inertia.Defer(resource.tabCounts)
	}
	page.Filters = pg.filtersProp(r, table.Filters)
	if table.SearchMode == schema.SearchModeEngine {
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
	pg.panel.liveList(r, resource, &page, optional.Value(table.InfiniteScroll))
	if page.SubNavigation, page.SubNavigationBadges, err = pg.listSubNavigation(r); err != nil {
		return web.Fail(err)
	}
	page.IconNodes = icons.Prop(page.HeaderActions, page.ActionStates, page.SubNavigation)
	withNulls(&page)

	return pages.Render(page, widgetProps)
}

// The drawings of the icons that the columns' and the actions' functions give a page of records.
func recordIconNodes(cells []schema.Icon, actions schema.RecordActionStates) schema.IconNodes {
	named := slices.Clone(cells)
	for _, states := range actions {
		for _, state := range states {
			named = append(named, state.Icon)
		}
	}

	return icons.Named(named...)
}

// Last, once nothing makes a prop live or merged: the contract writes null where the list has none.
func withNulls(page *pages.ResourcesIndex) {
	for _, prop := range []**inertia.Prop{&page.PageSummaries, &page.AllSummaries, &page.TabCounts, &page.Filters, &page.SavedViews, &page.RecordActions, &page.BulkActions, &page.RecordVersions} {
		*prop = cmp.Or(*prop, pages.Null())
	}
}

// Read once for the props that send them.
type indexRows struct {
	listing       recordList
	can           schema.RecordAbilities
	recordURLs    schema.RecordURLs
	recordActions schema.RecordActionStates
	bulkActions   schema.BulkActionNames
}

func (pg *resourcePages) rows(r *web.Request, query schema.TableQuery) (indexRows, error) {
	listing, err := pg.resource.listRecords(r, query)
	if err != nil {
		return indexRows{}, err
	}
	pg = pg.reading()
	read := indexRows{listing: listing, can: schema.RecordAbilities{}, recordURLs: schema.RecordURLs{}, recordActions: schema.RecordActionStates{}, bulkActions: schema.BulkActionNames{}}
	for _, row := range listing.Rows {
		key, err := pg.resource.routeKeyOf(row)
		if err != nil {
			return indexRows{}, err
		}
		if read.can[key], err = pg.abilities(r, row); err != nil {
			return indexRows{}, err
		}
		if err := pg.addRecordURL(r, row, read.can[key], read.recordURLs); err != nil {
			return indexRows{}, err
		}
		if pg.panel.accounts.IsGuestRead(r) {
			continue
		}
		if read.recordActions[key], err = pg.actionStates(r, pg.placed(placeRecord), row); err != nil {
			return indexRows{}, err
		}
		bulk, err := pg.bulkNames(r, row)
		if err != nil {
			return indexRows{}, err
		}
		if len(bulk) > 0 {
			read.bulkActions[key] = bulk
		}
	}
	if err := pg.completeRows(r, listing); err != nil {
		return indexRows{}, err
	}
	names, err := pg.resource.lazyColumns(r)
	if err != nil {
		return indexRows{}, err
	}
	withoutLazy(read.listing.Records, names)

	return read, nil
}

// addRecordURL adds to urls where the row of record leads, unless the renderer leads it to its page by itself: to its
// edit page where the user may update it, or else to its View page.
func (pg *resourcePages) addRecordURL(r *web.Request, record any, can []schema.RecordAbility, urls schema.RecordURLs) error {
	key, err := pg.resource.routeKeyOf(record)
	if err != nil {
		return err
	}
	if link := pg.resource.resolved.list.RecordURL; link != nil {
		urls[key], err = safeLink(r, link, record)
	} else if !pg.resource.hasEditPage() && slices.Contains(can, schema.RecordAbilityUpdate) {
		urls[key], err = pg.viewURL(r, can, key)
	}

	return err
}

// safeLink is where the table's own link leads the row of record, or nil for nowhere.
func safeLink(ctx context.Context, link func(ctx context.Context, record any) (string, error), record any) (*string, error) {
	location, err := link(ctx, record)
	if err != nil || location == "" || !safeurl.IsSafe(location) {
		return nil, err
	}

	return &location, nil
}

// addWidgetRecordURL is addRecordURL on a page that isn't the resource's: a simple resource's list opens its record's
// modal, and a nested record's pages are under a parent that the row doesn't name.
func (pg *resourcePages) addWidgetRecordURL(r *web.Request, record any, can []schema.RecordAbility, urls schema.RecordURLs) error {
	isLinked := pg.resource.resolved.list.RecordURL != nil
	switch {
	case !isLinked && pg.resource.isNested():
		key, err := pg.resource.routeKeyOf(record)
		urls[key] = nil
		return err
	case !isLinked && pg.resource.isSimple() && pg.resource.hasEditPage() && slices.Contains(can, schema.RecordAbilityUpdate):
		key, err := pg.resource.routeKeyOf(record)
		if err != nil {
			return err
		}
		location, err := pageURL(r, pg.resource, "edit", key)
		urls[key] = &location
		return err
	}

	return pg.addRecordURL(r, record, can, urls)
}

// completeRows adds to the rows of listing what its query doesn't read: the labels of the related records that cells
// choose, the links to those that cells show, the values of plugins' columns and the URLs of images. Every answer that
// draws the resource's table takes its rows through it, so that a cell reads the same wherever the table shows.
func (pg *resourcePages) completeRows(r *web.Request, listing recordList) error {
	if err := pg.labelCells(r, listing.Records); err != nil {
		return err
	}
	if err := pg.linkCells(r, listing); err != nil {
		return err
	}
	if err := pg.addedValues(r, listing); err != nil {
		return err
	}

	return pg.imageURLs(r, listing.Rows, &listing.Records)
}

// A filter whose related records the user may not list, or the tenant has no subscription for, offers none. The options
// that a filter reads for the user stay out of the schema, which other users share.
func (pg *resourcePages) filtersProp(r *web.Request, filters []schema.Filter) *inertia.Prop {
	if !slices.ContainsFunc(filters, func(filter schema.Filter) bool { return filter.Props["relationship"] != nil }) && !pg.resource.loadsFilterOptions() {
		return nil
	}

	return inertia.Lazy(func(ctx context.Context) ([]schema.Filter, error) {
		declared, err := pg.resource.declaredFor(r)
		if err != nil {
			return nil, err
		}
		filled := make([]schema.Filter, len(declared.Table.Filters))
		for i, filter := range declared.Table.Filters {
			filled[i] = filter
			if load := pg.resource.filterLoader(filter.Name); load != nil {
				found, err := load(ctx)
				if err != nil {
					return nil, err
				}
				filled[i] = withAllOptions(filter, found)
				continue
			}
			related, ok := pg.resource.filterRelated(ctx, filter.Name)
			if !ok || !pg.resource.filterPreloads(filter.Name) {
				continue
			}
			query := optionsQuery{Limit: optionsLimit + 1}
			resource, err := pg.related(r, related)
			if isForbidden(err) || web.StatusOf(err) == http.StatusPaymentRequired {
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

func withOptions(filter schema.Filter, found []schema.SelectOption) schema.Filter {
	if len(found) > optionsLimit {
		filter.Props = ownProps(filter)
		filter.Props["searchable"] = jsontext.Value("true")

		return withAllOptions(filter, found[:optionsLimit])
	}

	return withAllOptions(filter, found)
}

func withAllOptions(filter schema.Filter, found []schema.SelectOption) schema.Filter {
	props := ownProps(filter)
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

// A copy of filter's props to change, which a filter with none of its own, as a bare select filter, holds as nil.
func ownProps(filter schema.Filter) map[string]jsontext.Value {
	props := maps.Clone(filter.Props)
	if props == nil {
		props = map[string]jsontext.Value{}
	}

	return props
}

func isForbidden(err error) bool {
	var status interface{ StatusCode() int }

	return errors.As(err, &status) && status.StatusCode() == http.StatusForbidden
}

// A footer action's name follows its parent's, as publish.schedule-post, whose rules validate its input first.
func (pg *resourcePages) modal(r *web.Request) *web.Response {
	return pg.modalOn(r, r.PathValue("record"))
}

func (pg *resourcePages) modalOn(r *web.Request, key string) *web.Response {
	modal, err := pg.modalOf(r, key)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(modal).WithHeader("Cache-Control", "no-store")
}

func (pg *resourcePages) relationModal(r *web.Request) *web.Response {
	mp, err := pg.bindOffering(r, r.PathValue("relation"), offersRecordAction(r.URL.Query().Get("action")))
	if err != nil {
		return web.Fail(err)
	}

	return mp.modalOn(r, r.PathValue("related"))
}

func (pg *resourcePages) modalOf(r *web.Request, key string) (schema.ActionModal, error) {
	action, ok := pg.recordAction(r.URL.Query().Get("action"))
	if !ok || action.Kind == bind.ActionURL {
		return schema.ActionModal{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	record, err := pg.resource.find(r, key)
	if err != nil {
		return schema.ActionModal{}, err
	}
	if err := pg.shows(r, action, record); err != nil {
		return schema.ActionModal{}, err
	}
	var modal schema.ActionModal
	switch {
	case action.Parent != nil:
		modal, err = pg.footerModal(r, action, record)
	case action.Modal != nil:
		modal, err = action.Modal(r, record)
	}
	if err != nil {
		return modal, err
	}
	if len(modal.Fill) > 0 {
		access, err := bind.ResolveAccess(r, action.Inputs)
		if err != nil {
			return modal, err
		}
		labels, err := formLabels(r, action.Inputs, schema.OperationCreate, access, modal.Fill)
		if err != nil {
			return modal, err
		}
		if len(labels) > 0 {
			modal.OptionLabels = labels
		}
	}
	if action.Content != nil {
		if modal.Content, err = pg.resource.modalContent(pg.forViewer(r, record), action.Content, record); err != nil {
			return modal, err
		}
	}
	if action.Parent == nil && len(action.Footers) > 0 {
		modal.FooterActions, err = pg.footerStates(r, action, record)
		modal.IconNodes = icons.Of(modal.FooterActions)
	}

	return modal, err
}

func (pg *resourcePages) recordModal(r *web.Request) *inertia.Prop {
	values := r.URL.Query()
	key, edits := values.Get("edit"), values.Has("edit")
	modal := func(context.Context) (schema.RecordModal, error) {
		blank := schema.RecordModal{OptionLabels: schema.OptionLabels{}, FileURLs: schema.FileURLs{}, DownloadURLs: schema.FileURLs{}}
		if !edits {
			err := pg.resource.authorizeCreate(r)
			if err == nil {
				blank.OptionLabels, err = pg.resource.defaultLabels(r, nil)
			}
			return blank, err
		}
		record, err := pg.resource.find(r, key)
		if err != nil {
			return blank, err
		}
		if err := pg.resource.authorize(r, schema.RecordAbilityUpdate, record); err != nil {
			return blank, err
		}
		attributes, err := pg.resource.attributes(r, pageReader, record)
		if err != nil {
			return blank, err
		}
		// The modal has no place for the entries' links.
		if err := pg.formEntries(r, record, schema.OperationEdit, attributes, map[string]string{}); err != nil {
			return blank, err
		}
		blank.Record = &attributes
		if blank.LockedForm, err = pg.resource.lockedForm(r, record); err != nil {
			return blank, err
		}
		blank.OptionLabels, err = pg.resource.optionLabels(r, schema.OperationEdit, record)
		if err != nil {
			return blank, err
		}
		viewer := pg.resource.filesFor(r, record, func() (bool, error) {
			return isAllowed(pg.resource.authorize(r, schema.RecordAbilityView, record))
		})
		if blank.FileURLs, err = upload.FileURLs(r, pg.resource.formInputs(), attributes, viewer); err != nil {
			return blank, err
		}
		if blank.DownloadURLs, err = upload.DownloadURLs(r, pg.resource.formInputs(), attributes, viewer); err != nil {
			return blank, err
		}
		blank.FileDetails, err = upload.FileDetails(r, pg.resource.formInputs(), attributes, viewer)

		return blank, err
	}
	if edits || values.Has("create") {
		return inertia.Lazy(modal)
	}

	return inertia.Optional(modal)
}

func (pg *resourcePages) create(r *web.Request) *web.Response {
	if pg.resource.isSimple() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if _, err := pg.writes(r, nil, ""); err != nil {
		return web.Fail(err)
	}
	pg.panel.enterPage(r, schema.PageComponentResourcesCreate)
	form, err := pg.resource.recordForm(r, nil)
	if err != nil {
		return web.Fail(err)
	}
	formActions, err := pg.formActionStates(r, schema.OperationCreate, nil)
	if err != nil {
		return web.Fail(err)
	}
	actionStates, err := pg.recordLessStates(r, placeCreateHeader)
	if err != nil {
		return web.Fail(err)
	}
	headerActions, err := headerSchema(r, pg.placed(placeCreateHeader), actionStates)
	if err != nil {
		return web.Fail(err)
	}

	var tabs []schema.SubNavigationItem
	var tabBadges *inertia.Prop
	if c := clusterOf(pg.resource); c != nil {
		if tabs, tabBadges, err = pg.panel.clusterProps(r, c, pg.resource.listPath()); err != nil {
			return web.Fail(err)
		}
	}

	page := pages.ResourcesCreate{
		Resource: schemaProp(r, &pg.panel.broadcasting, pg.resource, func() (schemaChanges, error) {
			fill, err := pg.resource.filledWith(r, fillOf(r.URL.Query()))
			return schemaChanges{Crumbs: pg.crumbs(r), Form: form, Fill: fill}, err
		}),
		ActionBadges:        actionBadges(r, pg.placed(placeCreateHeader), actionStates),
		ActionStates:        actionStates,
		FormActions:         formActions,
		HeaderActions:       headerActions,
		IconNodes:           icons.Prop(headerActions, actionStates, formActions, tabs),
		SubNavigation:       tabs,
		SubNavigationBadges: tabBadges,
		OptionLabels: inertia.Lazy(func(context.Context) (schema.OptionLabels, error) {
			fill, err := pg.resource.filledWith(r, fillOf(r.URL.Query()))
			if err != nil {
				return nil, err
			}
			return pg.resource.defaultLabels(r, fill)
		}),
	}
	if page.Heading, err = pg.heading(r, RecordLessPageCreate); err != nil {
		return web.Fail(err)
	}
	return inertia.RenderPage(page)
}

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

func (pg *resourcePages) store(r *web.Request) *web.Response {
	trace := newTrace(pg.resource, "store")
	var writes *resource
	err := trace.authorize(r, func(r *web.Request) (err error) {
		writes, err = pg.writes(r, nil, "")
		return err
	})
	if err != nil {
		return pg.failed(r, err)
	}
	sent, err := writes.sentForm(r, writeForm)
	if err != nil {
		return pg.failed(r, err)
	}
	if sent.check != nil {
		_, err := writes.store(r, sent)
		return precognitionResponse(err)
	}
	var record any
	err = pg.transaction(r, func(r *web.Request) error {
		record, err = writes.store(r, sent)
		return err
	})
	if err != nil {
		return pg.failed(r, err)
	}
	if err := pg.savedToast(r, record, true, nil); err != nil {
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

// What a partial reload may leave out is a lazy prop, such as the header's actions and the selects' labels.
func (pg *resourcePages) show(r *web.Request) *web.Response {
	trace := newTrace(pg.resource, "view")
	record, err := pg.find(r, trace)
	if err != nil {
		return web.Fail(err)
	}
	pg = pg.reading()
	if err := trace.authorize(r, func(r *web.Request) error { return pg.authorizeViewPage(r, record) }); err != nil {
		return web.Fail(err)
	}
	if err := pg.panel.enterRecord(r, schema.PageComponentResourcesView, pg.resource, record); err != nil {
		return web.Fail(err)
	}
	attributes, err := pg.resource.attributes(r, pageReader, record)
	if err != nil {
		return web.Fail(err)
	}
	navigation := pg.recordNavigationProp(r, record, pg.authorizeViewPage)
	if pg.panel.accounts.IsGuestRead(r) {
		return pg.panel.accounts.GuestView(r, record, attributes, navigation, pg.viewEntries, pg.guestForm)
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
	actionStates := sync.OnceValues(func() (map[string]schema.RecordActionState, error) {
		return pg.actionStates(r, pg.placed(placeViewHeader), record)
	})
	headerActions := sync.OnceValues(func() ([]schema.ActionItem, error) {
		states, err := actionStates()
		if err != nil {
			return nil, err
		}
		return headerSchema(r, pg.placed(placeViewHeader), states)
	})
	viewer := pg.resource.filesFor(r, record, nil)
	page := pages.ResourcesView{
		Record:                   attributes,
		CanView:                  true,
		EntryURLs:                map[string]string{},
		HeaderWidgets:            headerWidgets,
		FooterWidgets:            footerWidgets,
		RecordNavigation:         navigation,
		RelationManagers:         tabs,
		RelationManagersCombined: pg.isCombined(),
		RelationManagerBadges:    managerBadges,
		Resource:                 pg.viewSchemaProp(r, record),
		ActionStates:             inertia.Lazy(func(context.Context) (map[string]schema.RecordActionState, error) { return actionStates() }),
		HeaderActions:            inertia.Lazy(func(context.Context) ([]schema.ActionItem, error) { return headerActions() }),
		OptionLabels: inertia.Lazy(func(context.Context) (schema.OptionLabels, error) {
			return pg.resource.optionLabels(r, schema.OperationView, record)
		}),
		FileURLs: inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
			return upload.FileURLs(ctx, pg.resource.formInputs(), attributes, viewer)
		}),
		DownloadURLs: inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
			return upload.DownloadURLs(ctx, pg.resource.formInputs(), attributes, viewer)
		}),
		FileDetails: pg.fileDetailsProp(attributes, viewer),
	}
	if page.ActionBadges, err = recordPageBadges(r, pg.placed(placeViewHeader), actionStates); err != nil {
		return web.Fail(err)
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
	page.IconNodes = inertia.Lazy(func(context.Context) (schema.IconNodes, error) {
		actions, err := headerActions()
		if err != nil {
			return nil, err
		}
		states, err := actionStates()
		return icons.Merge(page.EntryIcons, icons.Of(actions, states, tabs, page.SubNavigation)), err
	})
	if page.Discussion, err = pg.discussionProp(r, record); err != nil {
		return web.Fail(err)
	}
	page.AIAccess = pg.aiAccessProp(r, record)

	return pg.viewWithActivity(r, record, page, keyed)
}

func (pg *resourcePages) edit(r *web.Request) *web.Response {
	if pg.resource.isSimple() || !pg.resource.hasEditPage() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	trace := newTrace(pg.resource, "edit")
	record, err := pg.find(r, trace)
	if err != nil {
		return web.Fail(err)
	}
	pg = pg.reading()
	if err := trace.authorize(r, func(r *web.Request) error {
		_, err := pg.writes(r, record, schema.RecordAbilityUpdate)
		return err
	}); err != nil {
		return web.Fail(err)
	}
	if err := pg.panel.enterRecord(r, schema.PageComponentResourcesEdit, pg.resource, record); err != nil {
		return web.Fail(err)
	}
	attributes, err := pg.resource.attributes(r, pageReader, record)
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
	viewer := pg.resource.filesFor(r, record, func() (bool, error) {
		return isAllowed(pg.authorize(r, schema.RecordAbilityView, record))
	})
	actionStates := sync.OnceValues(func() (map[string]schema.RecordActionState, error) {
		return pg.editStates(r, record)
	})
	formActions := sync.OnceValues(func() (map[string]schema.RecordActionState, error) {
		return pg.formActionStates(r, schema.OperationEdit, record)
	})
	headerActions := sync.OnceValues(func() ([]schema.ActionItem, error) {
		states, err := actionStates()
		if err != nil {
			return nil, err
		}
		return headerSchema(r, pg.placed(placeEditHeader), states)
	})
	page := pages.ResourcesEdit{
		Record:        pages.Value(attributes),
		EntryURLs:     entryURLs,
		HeaderWidgets: headerWidgets,
		FooterWidgets: footerWidgets,
		RecordNavigation: pg.recordNavigationProp(r, record, func(r *web.Request, record any) error {
			return pg.authorize(r, schema.RecordAbilityUpdate, record)
		}),
		RelationManagers:         tabs,
		RelationManagersCombined: pg.isCombined(),
		RelationManagerBadges:    managerBadges,
		Resource:                 pg.recordSchemaProp(r, record),
		ActionStates:             inertia.Lazy(func(context.Context) (map[string]schema.RecordActionState, error) { return actionStates() }),
		FormActions:              inertia.Lazy(func(context.Context) (map[string]schema.RecordActionState, error) { return formActions() }),
		HeaderActions:            inertia.Lazy(func(context.Context) ([]schema.ActionItem, error) { return headerActions() }),
		CanView:                  inertia.Lazy(func(context.Context) (bool, error) { return isAllowed(pg.authorizeViewPage(r, record)) }),
		OptionLabels: inertia.Lazy(func(context.Context) (schema.OptionLabels, error) {
			return pg.resource.optionLabels(r, schema.OperationEdit, record)
		}),
		FileURLs: inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
			return upload.FileURLs(ctx, pg.resource.formInputs(), attributes, viewer)
		}),
		DownloadURLs: inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
			return upload.DownloadURLs(ctx, pg.resource.formInputs(), attributes, viewer)
		}),
		FileDetails: pg.fileDetailsProp(attributes, viewer),
	}
	if page.ActionBadges, err = recordPageBadges(r, pg.placed(placeEditHeader), actionStates); err != nil {
		return web.Fail(err)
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
	if page.Discussion, err = pg.discussionProp(r, record); err != nil {
		return web.Fail(err)
	}
	page.IconNodes = inertia.Lazy(func(context.Context) (schema.IconNodes, error) {
		actions, err := headerActions()
		if err != nil {
			return nil, err
		}
		states, err := actionStates()
		if err != nil {
			return nil, err
		}
		forms, err := formActions()
		return icons.Of(actions, states, forms, tabs, page.SubNavigation), err
	})

	return pages.Render(page, keyed)
}

func (pg *resourcePages) find(r *web.Request, trace trace) (any, error) {
	return trace.query(r, func(r *web.Request) (any, error) { return pg.resource.find(r, r.PathValue("record")) })
}

// A save that another save overtook writes nothing, and goes back with the conflict flash, which the form merges.
func (pg *resourcePages) update(r *web.Request) *web.Response {
	if !pg.resource.hasEditPage() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	trace := newTrace(pg.resource, "update")
	record, err := pg.find(r, trace)
	if err != nil {
		return pg.failed(r, err)
	}
	var writes *resource
	err = trace.authorize(r, func(r *web.Request) (err error) {
		writes, err = pg.writes(r, record, schema.RecordAbilityUpdate)
		return err
	})
	if err != nil {
		return pg.failed(r, err)
	}
	kind := writeForm
	section, _ := strconv.ParseBool(r.URL.Query().Get("_section"))
	if section {
		kind = writeSection
	}
	sent, err := writes.sentForm(r, kind)
	if err != nil {
		return pg.failed(r, err)
	}
	if sent.check != nil {
		return precognitionResponse(writes.update(r, record, sent))
	}
	if sent, err = writes.atVersion(r, record, sent); err != nil {
		return pg.failed(r, err)
	}
	sent.replaced = pg.editWrite()
	ctx, attached := upload.WithAttached(r.Context())
	r = r.WithContext(ctx)
	err = pg.transaction(r, func(r *web.Request) error { return writes.update(r, record, sent) })
	if conflict, ok := errors.AsType[*conflictError](err); ok {
		conflict.flash(r)
		return web.Back()
	}
	if err != nil {
		return pg.failed(r, err)
	}
	pg.panel.settleAttachments(r, pg.resource.Labels().Slug, attached)
	autosave, _ := strconv.ParseBool(r.URL.Query().Get("_autosave"))
	if !autosave {
		if err := pg.savedToast(r, record, false, nil); err != nil {
			return web.Fail(err)
		}
	}
	if pg.resource.isSimple() {
		return web.Back()
	}

	return pg.savedRedirect(r, record, false, section || autosave)
}

// A toast keeps the page and its form; a precognitive request, which no page follows, gets the failure as it is.
func (pg *resourcePages) failed(r *web.Request, err error) *web.Response {
	precognitive := precognitionOf(r) != nil
	tooMany, throttled := errors.AsType[*rate.TooManyAttemptsError](err)
	switch {
	case web.StatusOf(err) == http.StatusUnprocessableEntity || precognitive:
		return web.Fail(err)
	case throttled:
		seconds := strconv.FormatInt(wholeSeconds(tooMany.RetryAfter), 10)
		NewNotification(pg.panel.trans(r, "actions.throttled.title", nil)).
			Body(pg.panel.trans(r, "actions.throttled.body", map[string]string{"seconds": seconds})).
			Status(schema.StatusDanger).
			send(r)
		return web.Back()
	}

	return pg.panel.failure(r, err)
}

func (pg *resourcePages) transaction(r *web.Request, write func(r *web.Request) error) error {
	transactions := pg.panel.databaseTransactions
	// A page's action runs through pages of no resource.
	if pg.resource != nil {
		transactions = pg.resource.databaseTransactions(transactions)
	}
	if !transactions {
		return write(r)
	}

	return db.Transaction(r, func(ctx context.Context) error { return write(r.WithContext(ctx)) })
}

func (pg *resourcePages) schemaProp(r *web.Request) *inertia.Prop {
	return schemaProp(r, &pg.panel.broadcasting, pg.resource, func() (schemaChanges, error) {
		return schemaChanges{Crumbs: pg.crumbs(r)}, nil
	})
}

// The pages above the resource's own: its cluster's, and for a lens the list.
func (pg *resourcePages) crumbs(r *web.Request) []schema.Breadcrumb {
	var crumbs []schema.Breadcrumb
	base := pg.panel.base(r)
	if c := clusterOf(pg.resource); c != nil {
		crumbs = append(crumbs, c.crumb(r, base))
	}
	if pg.resource.lens != nil {
		list := pg.resource.navigationItem(r, base)
		crumbs = append(crumbs, schema.Breadcrumb{Title: list.Label, URL: &list.URL})
	}

	return crumbs
}

func (pg *resourcePages) listSubNavigation(r *web.Request) ([]schema.SubNavigationItem, *inertia.Prop, error) {
	if resource, record, key, slug := pg.resource.parentRecord(); resource != nil {
		owner := (&resourcePages{panel: pg.panel, resource: resource}).reading()
		return owner.recordNavigation(r, record, key, slug)
	}
	c := clusterOf(pg.resource)
	if c == nil {
		items, err := pg.resource.listItems(r, pg.panel.base(r))
		return items, nil, err
	}

	return pg.panel.clusterProps(r, c, pg.resource.listPath())
}

func (pg *resourcePages) pageSubNavigation(r *web.Request, record any, active string) ([]schema.SubNavigationItem, *inertia.Prop, error) {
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

func (pg *resourcePages) recordSchemaProp(r *web.Request, record any) *inertia.Prop {
	return schemaProp(r, &pg.panel.broadcasting, pg.resource, func() (schemaChanges, error) {
		lock, err := pg.resource.formLock(r, record)
		if err != nil {
			return schemaChanges{}, err
		}
		form, err := pg.resource.recordForm(r, record)
		return schemaChanges{Crumbs: pg.crumbs(r), Lock: lock, Form: form}, err
	})
}

// The View page shows no lock.
func (pg *resourcePages) viewSchemaProp(r *web.Request, record any) *inertia.Prop {
	return schemaProp(r, &pg.panel.broadcasting, pg.resource, func() (schemaChanges, error) {
		form, err := pg.resource.recordForm(r, record)
		return schemaChanges{Crumbs: pg.crumbs(r), Form: form}, err
	})
}

func (pg *resourcePages) writes(r *web.Request, record any, ability schema.RecordAbility) (*resource, error) {
	switch {
	case pg.resource == nil:
		return nil, auth.DenyAsNotFound()
	case record == nil:
		return pg.resource, pg.resource.authorizeCreate(r)
	}

	return pg.resource, pg.authorize(r, ability, record)
}

func (pg *resourcePages) canCreate(r *web.Request) (bool, error) {
	return isAllowed(pg.resource.authorizeCreate(r))
}

func (pg *resourcePages) abilities(r *web.Request, record any) ([]schema.RecordAbility, error) {
	abilities := []schema.RecordAbility{}
	for _, ability := range []schema.RecordAbility{schema.RecordAbilityView, schema.RecordAbilityUpdate, schema.RecordAbilityDelete} {
		if ability == schema.RecordAbilityView && pg.resource.pages.withoutView {
			continue
		}
		allowed, err := isAllowed(pg.authorize(r, ability, record))
		if err != nil {
			return nil, err
		}
		if allowed {
			abilities = append(abilities, ability)
		}
	}

	return abilities, nil
}

func (pg *resourcePages) viewURL(r *web.Request, can []schema.RecordAbility, key string) (*string, error) {
	if !slices.Contains(can, schema.RecordAbilityView) {
		return nil, nil
	}
	location, err := pageURL(r, pg.resource, "show", key)
	if err != nil {
		return nil, err
	}

	return &location, nil
}

// Every row's version where the table writes cells or moves its rows in a tree, or else that of each row that allows a bulk
// action which requires it: none for a resource that checks no versions.
func (pg *resourcePages) recordVersions(r *web.Request, rows []any, allowed schema.BulkActionNames, editable bool) (schema.Nullable[schema.RecordVersions], error) {
	var versioned []string
	for _, action := range bind.Actions(pg.placed(placeToolbar)) {
		if pg.takesVersion(action) {
			versioned = append(versioned, action.Schema.Name)
		}
	}
	if !pg.resource.checksVersion() || !editable && len(versioned) == 0 {
		return schema.Nullable[schema.RecordVersions]{}, nil
	}
	versions := schema.RecordVersions{}
	for _, row := range rows {
		key, err := pg.resource.routeKeyOf(row)
		if err != nil {
			return schema.Nullable[schema.RecordVersions]{}, err
		}
		if !editable && !slices.ContainsFunc(allowed[key], func(name string) bool { return slices.Contains(versioned, name) }) {
			continue
		}
		version, err := pg.resource.recordVersion(r, row)
		if err != nil {
			return schema.Nullable[schema.RecordVersions]{}, err
		}
		if versions[key], err = tagOf(key, version); err != nil {
			return schema.Nullable[schema.RecordVersions]{}, err
		}
	}

	return schema.NewNullable(versions), nil
}

// savedToast sends the toast of a save, which names left, the items that a copy goes without.
func (pg *resourcePages) savedToast(r *web.Request, record any, created bool, left []string) error {
	if hooked, ok, err := pg.resource.savedToast(r, record, created); ok || err != nil {
		if hooked != nil && err == nil {
			err = hooked.Send(r)
		}
		return err
	}
	message := "resources.notifications.saved"
	if created {
		message = "resources.notifications.created"
	}
	toast, err := pg.recordToast(r, message, record)
	if err != nil {
		return err
	}
	if len(left) > 0 {
		title, err := pg.resource.recordTitle(r, record)
		if err != nil {
			return err
		}
		body := "resources.notifications.not_copied"
		if title != "" {
			body = "resources.notifications.copied_without"
		}
		toast.Body(pg.panel.trans(r, body, map[string]string{"record": title, "items": strings.Join(left, ", ")}))
	}
	canView, err := isAllowed(pg.resource.authorizeViewPage(r, record))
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

// A page that the user may not open falls back to the edit page, then the View page, then the list.
func (pg *resourcePages) savedRedirect(r *web.Request, record any, created, section bool) *web.Response {
	page := pg.panel.editPageRedirect
	if created {
		page = pg.panel.createPageRedirect
	}
	if hooked, ok := pg.resource.savedPage(record, created); ok {
		page = hooked
	}
	if section {
		page = RedirectPageEdit
	}
	canView, err := isAllowed(pg.resource.authorizeViewPage(r, record))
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

	location, err := pageURL(r, pg.resource, verb, key)
	if err != nil {
		return web.Fail(err)
	}
	if query := r.URL.Query(); !created && query.Has(listParameter) {
		location += "?" + url.Values{listParameter: {query.Get(listParameter)}}.Encode()
	}

	return web.Redirect(location)
}

func (pg *resourcePages) redirect(r *web.Request, verb, key string) *web.Response {
	location, err := pageURL(r, pg.resource, verb, key)
	if err != nil {
		return web.Fail(err)
	}

	return web.Redirect(location)
}

func (pg *resourcePages) routeName(verb string) string {
	name, _, _ := routeOf(pg.resource)

	return pg.panel.routeName(name, verb)
}

func (pg *resourcePages) routeParams(ctx context.Context, params ...any) []any {
	_, before, _ := routeOf(pg.resource)

	return routeParams(ctx, append(before, params...)...)
}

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

// A denial is false rather than an error, for what a page shows.
func isAllowed(err error) (bool, error) {
	var denial *auth.Denial
	if errors.As(err, &denial) {
		return false, nil
	}

	return err == nil, err
}
