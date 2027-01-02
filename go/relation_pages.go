package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http"
	"net/url"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/pagination"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// The endpoints of a record's relation managers, under
// {resource}/{record}/relations/{relation}. Each request binds the manager to
// the record as its page does, so that every one checks the owner again: it
// must be in the user's scope, and its policy must let them update it, or
// view it for what the View page's managers offer. The related
// resource's ViewAny must let them reach its records, whose scope and policy
// then bound what the manager reads and writes. A write goes back to the
// page it came from, with a toast, as the resources' own writes do.

type ownerPage int

const (
	recordEdit ownerPage = iota
	recordView
)

const relationQuery = "relation"

const linkedField = "records"

const managerPrefix = "relationManager:"

type managed struct {
	*resourcePages
	owner any
}

func (pg *resourcePages) registeredManagers() []registeredManager {
	return pg.resource.relationManagers()
}

func (pg *resourcePages) owner(r *web.Request, key string, page ownerPage) (any, error) {
	record, err := pg.resource.find(r, key)
	if err != nil {
		return nil, err
	}
	ability := schema.RecordAbilityUpdate
	if page == recordView {
		ability = schema.RecordAbilityView
	}

	return record, pg.authorize(r, ability, record)
}

func (pg *resourcePages) relatedOf(r *web.Request, manager *relationManager) (*resource, error) {
	related, ok := pg.panel.resourceOf(manager.relatedModel())
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	allowed, err := isAllowed(related.authorizeViewAny(r))
	if err != nil {
		return nil, err
	}
	if !allowed {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return related, nil
}

func (pg *resourcePages) bindManager(r *web.Request, page ownerPage) (*managed, error) {
	return pg.bindManagerNamed(r, r.PathValue("relation"), page)
}

func (pg *resourcePages) bindManagerNamed(r *web.Request, name string, page ownerPage) (*managed, error) {
	at := slices.IndexFunc(pg.registeredManagers(), func(entry registeredManager) bool { return entry.manager.name() == name })
	if at < 0 {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	manager := pg.registeredManagers()[at].manager
	if pg.relationPage(name) != nil {
		page = recordView
	}
	if !manager.isShownOn(page) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	owner, err := pg.owner(r, r.PathValue("record"), page)
	if err != nil {
		return nil, err
	}
	related, err := pg.relatedOf(r, manager)
	if err != nil {
		return nil, err
	}

	return pg.boundTo(r, manager, related, owner, page == recordView && pg.relationPage(name) == nil)
}

// bindOffering binds the manager as the record's Edit page has it, or as its View page does where that page alone offers
// the user what offered looks for.
func (pg *resourcePages) bindOffering(r *web.Request, name string, offered func(mp *managed) bool) (*managed, error) {
	mp, err := pg.bindManagerNamed(r, name, recordEdit)
	if err == nil || pg.resource.pages.withoutView {
		return mp, err
	}
	if viewed, viewErr := pg.bindManagerNamed(r, name, recordView); viewErr == nil && offered(viewed) {
		return viewed, nil
	}

	return nil, err
}

func offersRecordAction(name string) func(mp *managed) bool {
	return func(mp *managed) bool {
		_, ok := mp.recordAction(name)
		return ok
	}
}

func offersBulkAction(name string) func(mp *managed) bool {
	return func(mp *managed) bool {
		_, ok := findAction(mp.placed(placeToolbar), name)
		return ok
	}
}

// bindForms binds the manager for its built-in writes, whose modals and pickers ask for more of it.
func (pg *resourcePages) bindForms(r *web.Request) (*managed, error) {
	return pg.bindOffering(r, r.PathValue("relation"), func(mp *managed) bool { return !mp.readOnly })
}

func offersTransfer(builtin bind.Builtin) func(mp *managed) bool {
	return func(mp *managed) bool {
		_, header := ownHeaderAction(mp.headerActions(), string(builtin))
		return header || offersBulkAction(string(builtin))(mp)
	}
}

func (pg *resourcePages) boundTo(ctx context.Context, manager *relationManager, related *resource, owner any, viewing bool) (*managed, error) {
	if !manager.isVisibleFor(ctx, owner) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	bound, err := manager.bind(related, owner)
	if err != nil {
		return nil, err
	}

	// The manager binds a copy of the panel's resource of R, of its users.
	return &managed{resourcePages: &resourcePages{panel: pg.panel, resource: bound, manager: manager, managedBy: managerOwner{pg.resource, owner}, readOnly: viewing && !manager.withoutReadOnly}, owner: owner}, nil
}

// A manager's table is an optional prop, unless it is eager or the URL opens its tab.
func (pg *resourcePages) managerProps(r *web.Request, record any, page ownerPage) ([]schema.RelationManagerTab, inertia.Props, *inertia.Prop, error) {
	tabs, props := []schema.RelationManagerTab{}, inertia.Props{}
	open := r.URL.Query().Get(relationQuery)
	var badged []*relationManager
	for _, entry := range pg.registeredManagers() {
		manager := entry.manager
		if pg.relationPage(manager.name()) != nil || !manager.isShownOn(page) {
			continue
		}
		related, ok := pg.panel.resourceOf(manager.relatedModel())
		if !ok {
			continue
		}
		allowed, err := isAllowed(related.authorizeViewAny(r))
		if err != nil {
			return nil, nil, nil, err
		}
		if !allowed || !manager.isVisibleFor(r, record) {
			continue
		}
		tabs = addTab(r.Context(), tabs, entry)
		if manager.hasBadge() {
			badged = append(badged, manager)
		}
		name := manager.name()
		table := func(context.Context) (schema.RelationManagerTable, error) {
			mp, err := pg.boundTo(r, manager, related, record, page == recordView)
			if err != nil {
				return schema.RelationManagerTable{}, err
			}
			return mp.table(namespaced(r, name))
		}
		if manager.isEager() || open == name || entry.group != nil && open == entry.group.name {
			props[managerPrefix+name] = inertia.Lazy(table)
		} else {
			props[managerPrefix+name] = inertia.Optional(table)
		}
	}
	if len(badged) == 0 {
		return tabs, props, nil, nil
	}
	prop := inertia.Defer(func(context.Context) (map[string]schema.NavigationBadge, error) {
		badges := map[string]schema.NavigationBadge{}
		for _, manager := range badged {
			badge := shownBadge(r, func(ctx context.Context) (*schema.NavigationBadge, error) {
				return manager.badgeFor(ctx, record)
			})
			if badge != nil {
				badges[manager.name()] = *badge
			}
		}
		return badges, nil
	})

	return tabs, props, prop, nil
}

func (pg *resourcePages) isCombined() *bool {
	if pg.resource.isCombinedWithFormTabs() {
		return new(true)
	}

	return nil
}

func addTab(ctx context.Context, tabs []schema.RelationManagerTab, entry registeredManager) []schema.RelationManagerTab {
	tab := entry.manager.tab(ctx)
	group := entry.group
	switch {
	case group == nil:
		return append(tabs, tab)
	case len(tabs) > 0 && tabs[len(tabs)-1].Name == group.name && len(tabs[len(tabs)-1].Managers) > 0:
		tabs[len(tabs)-1].Managers = append(tabs[len(tabs)-1].Managers, tab)
		return tabs
	}

	return append(tabs, schema.RelationManagerTab{Name: group.name, Label: group.labelIn(ctx), Icon: group.icon, Managers: []schema.RelationManagerTab{tab}})
}

// A list that another page embeds under a namespace, with that page's URL,
// which its page links keep.
type listNamespace struct {
	name  string
	outer *url.URL
}

type listNamespaceKey struct{}

// posts[page]=2 is page=2 under posts, and every other key is left out.
func namespaced(r *web.Request, namespace string) *web.Request {
	outer, _ := url.Parse(r.FullURL())
	inner := r.Clone(context.WithValue(r.Context(), listNamespaceKey{}, listNamespace{name: namespace, outer: outer}))
	inner.URL.RawQuery = namespacedQuery(r.URL.RawQuery, namespace)

	return r.WithHTTP(inner)
}

// listPage is the page of size that r asks for. Under a namespace, its links
// name param there, as posts[page], on the page that embeds the list.
func listPage(r *web.Request, size int, param string) pagination.Page {
	page := r.Page(size)
	if namespace, ok := r.Context().Value(listNamespaceKey{}).(listNamespace); ok {
		page.Name, page.URL = namespace.name+"["+param+"]", namespace.outer
	}

	return page
}

func namespacedQuery(query, namespace string) string {
	prefix := namespace + "["
	scoped := url.Values{}
	for _, pair := range strings.Split(query, "&") {
		key, value, _ := strings.Cut(pair, "=")
		key, err := url.QueryUnescape(key)
		if err != nil {
			continue
		}
		rest, ok := strings.CutPrefix(key, prefix)
		if !ok {
			continue
		}
		name, tail, ok := strings.Cut(rest, "]")
		if !ok {
			continue
		}
		value, err = url.QueryUnescape(value)
		if err != nil {
			continue
		}
		scoped.Add(name+tail, value)
	}

	return scoped.Encode()
}

func (mp *managed) table(r *web.Request) (schema.RelationManagerTable, error) {
	resource := mp.resource
	declared, err := resource.declaredFor(r)
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	declared.Table.Filters = withoutTrashedFilters(declared.Table.Filters)
	owners, err := mp.ownerStates(r)
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	if declared.Table.HeaderActions, err = mp.headerSchema(r, owners); err != nil {
		return schema.RelationManagerTable{}, err
	}
	if mp.readOnly {
		declared.Table.Importer = nil
		declared.Table.RecordActions = shownOf(declared.Table.RecordActions, mp.placed(placeRecord))
		declared.Table.ToolbarActions = shownOf(declared.Table.ToolbarActions, mp.placed(placeToolbar))
	}
	query, err := resource.tableQuery(r)
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	listing, err := resource.listRecords(r, query)
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	if err := resource.fillLoadedColumns(r, listing); err != nil {
		return schema.RelationManagerTable{}, err
	}
	indicators := listing.FilterIndicators
	if len(indicators) == 0 {
		indicators = nil
	}
	labels := schema.OptionLabels{}
	if !mp.readOnly {
		if labels, err = resource.defaultLabels(r, nil); err != nil {
			return schema.RelationManagerTable{}, err
		}
	}
	table := schema.RelationManagerTable{
		Resource:         declared,
		OptionLabels:     labels,
		Records:          listing.Records,
		FilterForms:      listing.FilterForms,
		FilterIndicators: indicators,
		Can:              schema.RecordAbilities{},
		RecordActions:    schema.RecordActionStates{},
		BulkActions:      schema.BulkActionNames{},
		Query:            query,

		HeaderActionStates: owners,
	}
	if summarizes(declared.Table) {
		all, err := resource.allSummaries(r, query)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		shown, err := resource.pageSummaries(r, query, listing)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		if all != nil {
			table.Summaries = &schema.TableSummaries{All: schema.NewNullable(all), Page: shown}
		}
	}
	reading := mp.reading()
	links := schema.RecordURLs{}
	for _, row := range listing.Rows {
		key, err := resource.routeKeyOf(row)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		if table.Can[key], err = reading.abilities(r, row); err != nil {
			return schema.RelationManagerTable{}, err
		}
		// A record of a manager has no page, so that only the table's own URLs lead its rows away.
		if link := resource.resolved.list.RecordURL; link != nil {
			if links[key], err = safeLink(r, link, row); err != nil {
				return schema.RelationManagerTable{}, err
			}
		}
		states, err := reading.actionStates(r, mp.placed(placeRecord), row)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		table.RecordActions[key] = states
		bulk, err := reading.bulkNames(r, row)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		if len(bulk) > 0 {
			table.BulkActions[key] = bulk
		}
	}
	if len(links) > 0 {
		table.RecordURLs = links
	}
	if err := reading.completeRows(r, listing); err != nil {
		return schema.RelationManagerTable{}, err
	}
	named := slices.Clone(listing.CellIcons)
	for _, state := range owners {
		named = append(named, state.Icon)
	}
	table.RecordIconNodes = recordIconNodes(named, table.RecordActions)
	table.Resource.IconNodes = icons.Of(table.Resource)
	versions, err := mp.recordVersions(r, listing.Rows, table.BulkActions, !mp.readOnly && hasEditableCells(declared.Table))
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	if value, ok := versions.Value(); ok && len(value) > 0 {
		table.RecordVersions = &value
	}

	return table, nil
}

// The built-ins that a read-only manager leaves out.
func isWrite(builtin bind.Builtin) bool {
	return !slices.Contains([]bind.Builtin{bind.BuiltinNone, bind.BuiltinView, bind.BuiltinExport}, builtin)
}

func withoutWrites(items []bind.ActionItem) []bind.ActionItem {
	var kept []bind.ActionItem
	for _, item := range items {
		if item.Action != nil && !isWrite(item.Action.Builtin) {
			kept = append(kept, item)
		} else if item.Group != nil {
			if left := withoutWrites(item.Group.Items); len(left) > 0 {
				group := *item.Group
				group.Items = left
				kept = append(kept, bind.ActionItem{Group: &group})
			}
		}
	}

	return kept
}

// The part of a table's schema that shows actions.
func shownOf(items []schema.ActionItem, actions []bind.ActionItem) []schema.ActionItem {
	kept := []schema.ActionItem{}
	for _, item := range items {
		if item.Action != nil {
			if _, ok := findAction(actions, item.Action.Name); ok {
				kept = append(kept, item)
			}
		} else if item.Group != nil {
			if left := shownOf(item.Group.Group, actions); len(left) > 0 {
				group := *item.Group
				group.Group = left
				kept = append(kept, schema.ActionItem{Group: &group})
			}
		}
	}

	return kept
}

func (mp *managed) headerActions() []bind.ActionItem {
	if mp.readOnly {
		return withoutWrites(mp.manager.headerActions())
	}

	return mp.manager.headerActions()
}

// An action on the owner runs at the owner's URLs, so it is none of the manager's, whatever its name.
func ownHeaderAction(items []bind.ActionItem, name string) (*bind.Action, bool) {
	return findAction(slices.DeleteFunc(slices.Clone(items), func(item bind.ActionItem) bool { return item.Action.OnOwner }), name)
}

func (mp *managed) ownerStates(r *web.Request) (map[string]schema.RecordActionState, error) {
	actions := mp.manager.ownerActions()
	if len(actions) == 0 {
		return nil, nil
	}
	states, err := (&resourcePages{panel: mp.panel, resource: mp.managedBy.resource}).reading().actionStates(r, actions, mp.owner)
	if len(states) == 0 {
		return nil, err
	}

	return states, err
}

func (mp *managed) header(r *web.Request) ([]bind.ActionItem, error) {
	var offered []bind.ActionItem
	for _, item := range mp.headerActions() {
		if item.Action.OnOwner {
			offered = append(offered, item)
			continue
		}
		switch item.Action.Builtin {
		case bind.BuiltinCreate:
			allowed, err := mp.canCreate(r)
			if err != nil {
				return nil, err
			}
			if !allowed {
				continue
			}
		case bind.BuiltinExport, bind.BuiltinImport:
			allowed, err := isAllowed(mp.resource.authorizeTransfer(r, item.Action.Builtin))
			if err != nil {
				return nil, err
			}
			if !allowed {
				continue
			}
		}
		offered = append(offered, item)
	}

	return offered, nil
}

func (mp *managed) headerSchema(r *web.Request, states map[string]schema.RecordActionState) ([]schema.ActionItem, error) {
	offered, err := mp.header(r)
	if err != nil {
		return nil, err
	}
	offered = slices.DeleteFunc(offered, func(item bind.ActionItem) bool {
		_, shown := states[item.Action.Schema.Name]
		return item.Action.OnOwner && !shown
	})
	shown, err := actionSchema(r, offered)
	if err != nil {
		return nil, err
	}
	title := mp.resource.declaration().schema.RecordTitleAttribute
	for i, item := range offered {
		picker := item.Action.Picker
		if picker == nil || title == nil {
			continue
		}
		relationship := &schema.Relationship{TitleAttribute: *title}
		if picker.Preload {
			relationship.Preload = new(true)
		}
		field := &schema.Select{
			FieldBase:    schema.FieldBase{Name: linkedField, Label: names.Title(mp.resource.Labels().In(r).PluralModelLabel), Required: true},
			Multiple:     new(true),
			Relationship: relationship,
		}
		if picker.TableSelect {
			field.TableSelect = new(true)
		}
		component, err := schema.ComponentOf(schema.BuiltinComponent{Select: field})
		if err != nil {
			return nil, err
		}
		shown[i].Action.Schema = []schema.Component{component}
		if item.Action.Builtin == bind.BuiltinAttach && mp.manager.joinForm != nil {
			joined, err := mp.manager.joinSchema(r)
			if err != nil {
				return nil, err
			}
			shown[i].Action.Schema = append(shown[i].Action.Schema, joined...)
		}
	}

	return shown, nil
}

func (mp *managed) offersHeader(r *web.Request, name string) (*bind.Action, error) {
	offered, err := mp.header(r)
	if err != nil {
		return nil, err
	}
	action, ok := ownHeaderAction(offered, name)
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return action, nil
}

func (mp *managed) offersRow(builtin bind.Builtin) (*bind.Action, error) {
	action, ok := findAction(mp.placed(placeRecord), string(builtin))
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return action, nil
}

// findShowing returns the related record at key, on which action, the Edit or View that opens the modal, shows.
func (mp *managed) findShowing(r *web.Request, action *bind.Action, key string) (any, error) {
	record, err := mp.resource.find(r, key)
	if err != nil {
		return nil, err
	}
	if action.Visible != nil && !action.Visible(r, record) {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return record, nil
}

func (pg *resourcePages) relationStore(r *web.Request) *web.Response {
	mp, err := pg.bindForms(r)
	if err != nil {
		return web.Fail(err)
	}
	if _, err := mp.offersHeader(r, string(bind.BuiltinCreate)); err != nil {
		return web.Fail(err)
	}
	writes, err := mp.writes(r, nil, "")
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
	if err := mp.transaction(r, func(r *web.Request) error {
		record, err = writes.store(r, sent)
		return err
	}); err != nil {
		return pg.failed(r, err)
	}
	if err := mp.modalToast(r, record, true); err != nil {
		return pg.failed(r, err)
	}

	return web.Back()
}

func (pg *resourcePages) relationEdit(r *web.Request) *web.Response {
	viewing := r.URL.Query().Get("operation") == string(schema.OperationView)
	name, operation, bound := bind.BuiltinEdit, schema.OperationEdit, pg.bindForms
	if viewing {
		name, operation, bound = bind.BuiltinView, schema.OperationView, func(r *web.Request) (*managed, error) { return pg.bindManager(r, recordView) }
	}
	mp, err := bound(r)
	if err != nil {
		return web.Fail(err)
	}
	action, err := mp.offersRow(name)
	if err != nil {
		return web.Fail(err)
	}
	record, err := mp.findShowing(r, action, r.PathValue("related"))
	if err != nil {
		return web.Fail(err)
	}
	if viewing {
		err = mp.resource.authorizeViewPage(r, record)
	} else {
		err = mp.resource.authorize(r, schema.RecordAbilityUpdate, record)
	}
	if err != nil {
		return web.Fail(err)
	}
	if related := mp.viewedResource(); viewing && related != nil {
		view, err := (&resourcePages{panel: pg.panel, resource: related}).reading().recordViewOf(r, record, related.filesFor(r, record, nil))
		if err != nil {
			return web.Fail(err)
		}
		view.Resource.IconNodes = icons.Merge(view.Resource.IconNodes, icons.Of(view.Resource))
		return web.JSON(view)
	}
	attributes, err := mp.resource.attributes(r, pageReader, record)
	if err != nil {
		return web.Fail(err)
	}
	// The modal has no place for the entries' links.
	if err := mp.formEntries(r, record, operation, attributes, map[string]string{}); err != nil {
		return web.Fail(err)
	}
	labels, err := mp.resource.optionLabels(r, operation, record)
	if err != nil {
		return web.Fail(err)
	}
	viewer := mp.resource.filesFor(r, record, func() (bool, error) {
		return isAllowed(mp.resource.authorize(r, schema.RecordAbilityView, record))
	})
	inputs := mp.resource.formInputs()
	fileURLs, err := upload.FileURLs(r, inputs, attributes, viewer)
	if err != nil {
		return web.Fail(err)
	}
	downloadURLs, err := upload.DownloadURLs(r, inputs, attributes, viewer)
	if err != nil {
		return web.Fail(err)
	}
	fileDetails, err := upload.FileDetails(r, inputs, attributes, viewer)
	if err != nil {
		return web.Fail(err)
	}
	modal := map[string]any{"record": attributes, "optionLabels": labels, "fileUrls": fileURLs, "downloadUrls": downloadURLs}
	if fileDetails != nil {
		modal["fileDetails"] = fileDetails
	}
	if !viewing {
		locked, err := mp.resource.lockedForm(r, record)
		if err != nil {
			return web.Fail(err)
		}
		if locked != nil {
			modal["lockedForm"] = locked
		}
	}

	return web.JSON(modal)
}

// viewedResource returns the resource whose View page the manager's View shows: one with an infolist, or any for a
// manager without a form. The fields of a join row are in the manager's form alone, and the URLs of a resource nested
// under another name a parent that the manager doesn't know.
func (mp *managed) viewedResource() *resource {
	related := mp.resource
	if mp.manager.nested == nil {
		found, ok := mp.panel.resourceOf(mp.manager.relatedModel())
		if !ok || found.isNested() {
			return nil
		}
		related = found
	}
	hasInfolist := related.resolved.entries.infolist != nil && mp.manager.joinFields.Inputs == nil
	if hasInfolist || len(mp.resource.resolved.declared.Form.Components) == 0 {
		return related
	}

	return nil
}

func (pg *resourcePages) relationUpdate(r *web.Request) *web.Response {
	mp, err := pg.bindForms(r)
	if err != nil {
		return web.Fail(err)
	}
	action, err := mp.offersRow(bind.BuiltinEdit)
	if err != nil {
		return web.Fail(err)
	}
	record, err := mp.findShowing(r, action, r.PathValue("related"))
	if err != nil {
		return pg.failed(r, err)
	}
	writes, err := mp.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return pg.failed(r, err)
	}
	sent, err := writes.sentForm(r, writeForm)
	if err != nil {
		return pg.failed(r, err)
	}
	if sent.check != nil {
		return precognitionResponse(writes.update(r, record, sent))
	}
	if sent, err = writes.atVersion(r, record, sent); err != nil {
		return pg.failed(r, err)
	}
	sent.replaced = mp.editWrite()
	err = mp.transaction(r, func(r *web.Request) error { return writes.update(r, record, sent) })
	if conflict, ok := errors.AsType[*conflictError](err); ok {
		conflict.flash(r)
		return web.Back()
	}
	if err != nil {
		return pg.failed(r, err)
	}
	if err := mp.modalToast(r, record, false); err != nil {
		return pg.failed(r, err)
	}

	return web.Back()
}

func (mp *managed) modalToast(r *web.Request, record any, created bool) error {
	if toast, ok, err := mp.resource.savedToast(r, record, created); ok || err != nil {
		if toast != nil && err == nil {
			err = toast.Send(r)
		}
		return err
	}
	message := "resources.saved"
	if created {
		message = "resources.created"
	}
	NewNotification(mp.panel.trans(r, message, nil)).Status(schema.StatusSuccess).send(r)

	return nil
}

// Edit and View open the manager's modals, so a run of them is a 404.
func (pg *resourcePages) relationAction(r *web.Request) *web.Response {
	mp, err := pg.bindOffering(r, r.PathValue("relation"), offersRecordAction(r.PathValue("action")))
	if err != nil {
		return web.Fail(err)
	}
	action, ok := findAction(mp.placed(placeRecord), r.PathValue("action"))
	if !ok || action.Kind == bind.ActionURL || action.Builtin == bind.BuiltinEdit || action.Builtin == bind.BuiltinView {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if err := mp.authorizeKey(r, action.Builtin); err != nil {
		return pg.failed(r, err)
	}
	key := r.PathValue("related")
	message := map[bind.Builtin]string{
		bind.BuiltinDelete:      "resources.notifications.deleted",
		bind.BuiltinRestore:     "resources.notifications.restored",
		bind.BuiltinForceDelete: "resources.notifications.force_deleted",
		bind.BuiltinDetach:      "relation_managers.detached",
		bind.BuiltinDissociate:  "relation_managers.dissociated",
	}[action.Builtin]
	if message == "" {
		record, err := mp.resource.find(r, key)
		if err != nil {
			return web.Fail(err)
		}
		if err := mp.offers(r, action, record); err != nil {
			return web.Fail(err)
		}
		pg.placeManaged(r, mp)
		if answer := mp.asked(r, action); answer != nil {
			return answer
		}
		return mp.answerOnRecord(r, action, key, record)
	}
	if asksOnly(r) {
		record, err := mp.resource.find(r, key)
		if err != nil {
			return web.Fail(err)
		}
		if err := mp.offers(r, action, record); err != nil {
			return web.Fail(err)
		}
		if action.Builtin == bind.BuiltinDissociate {
			if err := mp.resource.checkFormLock(r, record); err != nil {
				return web.Fail(err)
			}
		}
		return mp.asked(r, action)
	}
	// A built-in's refusal, as a missing record's, goes back with its toast,
	// as the resource's own writes do.
	var current any
	err = db.Transaction(r, func(ctx context.Context) error {
		r := r.WithContext(ctx)
		record, err := mp.resource.find(r, key)
		if err != nil {
			return err
		}
		if current, err = mp.resource.lockRecord(r, record); err != nil {
			return err
		}
		if err := mp.offers(r, action, current); err != nil {
			return err
		}
		version, err := mp.namedVersion(r, action, current)
		if err != nil {
			return err
		}
		if version != "" {
			if err := mp.sameRun(r, action, current, version); err != nil {
				return err
			}
		}
		return mp.runBuiltin(r, action, key, current)
	})
	if err != nil {
		return pg.failed(r, err)
	}
	switch action.Builtin {
	case bind.BuiltinDelete:
		if err := mp.deletedToast(r, key, current); err != nil {
			return web.Fail(err)
		}
	case bind.BuiltinRestore, bind.BuiltinForceDelete:
		toast, err := mp.recordToast(r, message, current)
		if err != nil {
			return web.Fail(err)
		}
		toast.send(r)
	default:
		NewNotification(pg.panel.trans(r, message, nil)).Status(schema.StatusSuccess).send(r)
	}

	return web.Back()
}

func (mp *managed) runBuiltin(r *web.Request, action *bind.Action, key string, record any) error {
	if action.Builtin == bind.BuiltinRestore || action.Builtin == bind.BuiltinForceDelete {
		return mp.runRecovery(r, action, record, "")
	}
	if action.Builtin == bind.BuiltinDelete {
		return mp.deleteWithEvent(r, mp.resource, action, record, action.Schema.Name, "")
	}
	if action.Builtin == bind.BuiltinDissociate {
		if err := mp.resource.checkFormLock(r, record); err != nil {
			return err
		}
	}
	if err := mp.resource.unlink(r, action.Builtin, record); err != nil {
		return err
	}
	title, err := mp.resource.reportedTitle(r, record)
	if err != nil {
		return err
	}
	if err := dispatchWrite(mp.resource.logged(r), ActionRan{Panel: panelOf(r), Resource: mp.resource.Labels().Slug, Key: key, Title: title, Action: action.Schema.Name, Actor: auth.ID(r)}); err != nil {
		return err
	}

	return mp.tellDetached(r, record)
}

func (pg *resourcePages) relationBulkAction(r *web.Request) *web.Response {
	mp, err := pg.bindOffering(r, r.PathValue("relation"), offersBulkAction(r.PathValue("action")))
	if err != nil {
		return web.Fail(err)
	}
	pg.placeManaged(r, mp)

	return mp.bulkAction(r)
}

func (pg *resourcePages) relationLinkOptions(r *web.Request) *web.Response {
	if r.PathValue("field") != linkedField {
		return web.Abort(http.StatusNotFound)
	}
	mp, err := pg.bindForms(r)
	if err != nil {
		return web.Fail(err)
	}
	action, err := mp.linking(r)
	if err != nil {
		return web.Fail(err)
	}
	found, err := mp.linkable(r, action, bind.AskedText(r.URL.Query().Get("search")))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

func (pg *resourcePages) relationLink(r *web.Request) *web.Response {
	mp, err := pg.bindForms(r)
	if err != nil {
		return web.Fail(err)
	}
	action, err := mp.linking(r)
	if err != nil {
		return web.Fail(err)
	}
	if err := mp.authorizeKey(r, action.Builtin); err != nil {
		return pg.failed(r, err)
	}
	var joined db.Values
	if action.Builtin == bind.BuiltinAttach && mp.manager.joinForm != nil {
		values, err := validate.Values(r)
		if err != nil {
			return web.Fail(err)
		}
		if joined, err = mp.manager.joinValues(r, values); err != nil {
			return web.Fail(err)
		}
	}
	keys, err := linkedKeys(r)
	if err != nil {
		return web.Fail(err)
	}
	err = db.Transaction(r, func(ctx context.Context) error {
		r := r.WithContext(ctx)
		for _, key := range keys {
			if err := mp.link(r, action, key, joined); err != nil {
				return err
			}
		}
		return mp.tellLinks(r, keys, nil)
	})
	if err != nil {
		return pg.failed(r, err)
	}
	message := map[bind.Builtin]string{bind.BuiltinAttach: "relation_managers.attached", bind.BuiltinAssociate: "relation_managers.associated"}[action.Builtin]
	NewNotification(pg.panel.trans(r, message, nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}

// authorizeKey refuses a link or an unlink that writes the foreign key of the manager's records to a user whose form of
// their resource locks the key's field. A form without that field leaves the decision to their policy.
func (pg *resourcePages) authorizeKey(ctx context.Context, builtin bind.Builtin) error {
	if pg.manager == nil || builtin != bind.BuiltinAssociate && builtin != bind.BuiltinDissociate {
		return nil
	}
	related, ok := pg.panel.resourceOf(pg.manager.relatedModel())
	if !ok {
		return nil
	}
	access, err := bind.ResolveAccess(ctx, related.formInputs())
	if err != nil {
		return err
	}
	morph := pg.manager.morphType.Column
	if access.IsLocked(pg.manager.resolved.ForeignKey) || morph != "" && access.IsLocked(morph) {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return nil
}

func (mp *managed) linking(r *web.Request) (*bind.Action, error) {
	action, ok := ownHeaderAction(mp.headerActions(), r.PathValue("action"))
	if !ok || action.Picker == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return action, nil
}

func linkedKeys(r *web.Request) ([]string, error) {
	var input struct {
		Records []jsontext.Value `json:"records"`
	}
	if err := json.UnmarshalRead(r.Body, &input); err != nil {
		return nil, web.Errorf(http.StatusBadRequest, "Bad Request")
	}
	keys := []string{}
	for _, value := range input.Records {
		var key any
		if err := json.Unmarshal(value, &key); err != nil {
			continue
		}
		switch key := key.(type) {
		case string:
			keys = append(keys, key)
		case float64:
			keys = append(keys, string(value))
		}
	}
	if len(keys) == 0 {
		var invalid validation.Errors
		invalid.Add(linkedField, messages.Attribute(messages.Message(r, "validation.required"), linkedField))
		return nil, &web.InputError{Fields: invalid}
	}

	return keys, nil
}

func (mp *managed) linkable(r *web.Request, action *bind.Action, search string) ([]schema.SelectOption, error) {
	return mp.resource.linkable(r, action, search)
}

func (mp *managed) link(r *web.Request, action *bind.Action, key string, joined db.Values) error {
	record, err := mp.resource.lockLinkable(r, action, key)
	if err != nil {
		return err
	}
	if record == nil {
		return invalidRecord(r)
	}
	if err := mp.resource.authorize(r, schema.RecordAbilityUpdate, record); err != nil {
		return err
	}
	if action.Builtin == bind.BuiltinAssociate {
		if err := mp.resource.checkFormLock(r, record); err != nil {
			return err
		}
	}
	if err := mp.resource.linkRecord(r, action.Builtin, record, joined); err != nil {
		if action.Builtin == bind.BuiltinAttach && lostRace(err) {
			return invalidRecord(r)
		}
		return err
	}
	routeKey, err := mp.resource.routeKeyOf(record)
	if err != nil {
		return err
	}
	title, err := mp.resource.reportedTitle(r, record)
	if err != nil {
		return err
	}

	return dispatchWrite(mp.resource.logged(r), ActionRan{Panel: panelOf(r), Resource: mp.resource.Labels().Slug, Key: routeKey, Title: title, Action: action.Schema.Name, Actor: auth.ID(r)})
}

func lostRace(err error) bool {
	failed, ok := errors.AsType[*db.QueryError](err)

	// MariaDB refuses a key newer than the transaction's snapshot with its error 1020, not as a duplicate.
	return ok && (failed.Failure == db.UniqueViolation || failed.Code == "1020")
}

func invalidRecord(ctx context.Context) error {
	var invalid validation.Errors
	invalid.Add(linkedField, messages.Message(ctx, "validation.record"))

	return &web.InputError{Fields: invalid}
}

// The manager's table shows its filters on whichever page shows it.
func (pg *resourcePages) filteredManager(r *web.Request) (*managed, error) {
	if mp, err := pg.bindManager(r, recordView); err == nil {
		return mp, nil
	}

	return pg.bindManager(r, recordEdit)
}

func (pg *resourcePages) relationFilterOptions(r *web.Request) *web.Response {
	mp, err := pg.filteredManager(r)
	if err != nil {
		return web.Fail(err)
	}

	return mp.filterOptions(r)
}

func (pg *resourcePages) relationFilterFieldOptions(r *web.Request) *web.Response {
	mp, err := pg.filteredManager(r)
	if err != nil {
		return web.Fail(err)
	}

	return mp.filterFieldOptions(r)
}

func (pg *resourcePages) relationFieldOptions(r *web.Request) *web.Response {
	mp, err := pg.bindForms(r)
	if err != nil {
		return web.Fail(err)
	}

	return mp.fieldOptions(r)
}
