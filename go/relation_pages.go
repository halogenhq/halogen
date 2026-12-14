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
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// The endpoints of a record's relation managers, under
// {resource}/{record}/relations/{relation}. Each request binds the manager to
// the record as its page does, so that every one checks the owner again: it
// must be in the user's scope, and its policy must let them update it, or
// view it for the View page's managers, which only read. The related
// resource's ViewAny must let them reach its records, whose scope and policy
// then bound what the manager reads and writes. A write goes back to the
// page it came from, with a toast, as the resources' own writes do.

// recordPage is a record's page whose managers a request reads.
type recordPage int

// The record pages that show relation managers.
const (
	recordEdit recordPage = iota
	recordView
)

// relationQuery is the query string's key that opens a manager's tab, or a
// group's, such as ?relation=posts.
const relationQuery = "relation"

// linkedField is the field of an Attach's and an Associate's modal that holds
// the keys of the records to link.
const linkedField = "records"

// managerPrefix is the prefix of the prop of a manager's table, such as
// relationManager:posts.
const managerPrefix = "relationManager:"

// managed is a manager bound to its owner: the pages of its resource of the
// owner's related records.
type managed[U auth.Authenticatable] struct {
	*resourcePages[U]
	owner any
}

// registeredManagers returns the relation managers of the resource's record
// pages.
func (pg *resourcePages[U]) registeredManagers() []registeredManager {
	if managers, ok := pg.resource.(interface{ relationManagers() []registeredManager }); ok {
		return managers.relationManagers()
	}

	return nil
}

// owner returns the record whose route key is key, as the owner of the
// managers of page: within the resource's scope, which the policy lets the
// user update on the edit page and view on the View page.
func (pg *resourcePages[U]) owner(r *web.Request, key string, page recordPage) (any, error) {
	record, err := pg.resource.Find(r, key)
	if err != nil {
		return nil, err
	}
	ability := schema.RecordAbilityUpdate
	if page == recordView {
		ability = schema.RecordAbilityView
	}

	return record, pg.resource.Authorize(r, ability, record)
}

// relatedOf returns the panel's resource of manager's related records,
// which must let the user list them: a 404 without one, and a 403 for a
// user whom its ViewAny denies.
func (pg *resourcePages[U]) relatedOf(r *web.Request, manager relationManaging) (AnyResource, error) {
	related, ok := pg.panel.resourceOf(manager.relatedModel())
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	allowed, err := isAllowed(related.AuthorizeViewAny(r))
	if err != nil {
		return nil, err
	}
	if !allowed {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return related, nil
}

// bindManager returns the manager that the route's relation names, bound to
// the record that its record names, as page authorizes it. An unknown
// relation or record, and a manager that the owner hides, are a 404.
func (pg *resourcePages[U]) bindManager(r *web.Request, page recordPage) (*managed[U], error) {
	return pg.bindManagerNamed(r, r.PathValue("relation"), page)
}

// bindManagerNamed returns the manager named name bound to the record of
// the request's page, as bindManager does.
func (pg *resourcePages[U]) bindManagerNamed(r *web.Request, name string, page recordPage) (*managed[U], error) {
	at := slices.IndexFunc(pg.registeredManagers(), func(entry registeredManager) bool { return entry.manager.name() == name })
	if at < 0 {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	manager := pg.registeredManagers()[at].manager
	if pg.relationPage(name) != nil {
		page = recordView
	}
	owner, err := pg.owner(r, r.PathValue("record"), page)
	if err != nil {
		return nil, err
	}
	related, err := pg.relatedOf(r, manager)
	if err != nil {
		return nil, err
	}

	return pg.boundTo(manager, related, owner)
}

// boundTo returns manager bound to owner, within related's scope, or a 404
// when the manager hides on owner.
func (pg *resourcePages[U]) boundTo(manager relationManaging, related AnyResource, owner any) (*managed[U], error) {
	if !manager.isVisibleFor(owner) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	bound, err := manager.bind(related, owner)
	if err != nil {
		return nil, err
	}

	return &managed[U]{resourcePages: &resourcePages[U]{panel: pg.panel, resource: bound, manager: manager}, owner: owner}, nil
}

// managerProps returns the tabs of the managers that record's page shows
// the user, those whose related resource lets them list its records and
// that show on the record, with each manager's table as a lazy prop: sent
// with the page when the manager is eager or the URL's relation opens its
// tab, and otherwise when a partial reload asks for it, as the tab does
// once it shows. The prop binds the manager again whenever it resolves. The
// tabs' badges are one deferred prop, relationManagerBadges, or nil when no
// tab has a badge.
func (pg *resourcePages[U]) managerProps(r *web.Request, record any, page recordPage) ([]schema.RelationManagerTab, inertia.Props, *inertia.Prop, error) {
	tabs, props := []schema.RelationManagerTab{}, inertia.Props{}
	open := r.URL.Query().Get(relationQuery)
	key, err := pg.resource.RouteKey(record)
	if err != nil {
		return nil, nil, nil, err
	}
	var badged []relationManaging
	for _, entry := range pg.registeredManagers() {
		manager := entry.manager
		if pg.relationPage(manager.name()) != nil {
			continue
		}
		related, ok := pg.panel.resourceOf(manager.relatedModel())
		if !ok {
			continue
		}
		allowed, err := isAllowed(related.AuthorizeViewAny(r))
		if err != nil {
			return nil, nil, nil, err
		}
		if !allowed || !manager.isVisibleFor(record) {
			continue
		}
		tabs = addTab(tabs, entry)
		if manager.hasBadge() {
			badged = append(badged, manager)
		}
		name := manager.name()
		table := func(context.Context) (schema.RelationManagerTable, error) {
			owner, err := pg.owner(r, key, page)
			if err != nil {
				return schema.RelationManagerTable{}, err
			}
			mp, err := pg.boundTo(manager, related, owner)
			if err != nil {
				return schema.RelationManagerTable{}, err
			}
			return mp.table(namespaced(r, name), page)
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
	badges := inertia.Defer(func(context.Context) (map[string]schema.NavigationBadge, error) {
		owner, err := pg.owner(r, key, page)
		if err != nil {
			return nil, err
		}
		badges := map[string]schema.NavigationBadge{}
		for _, manager := range badged {
			badge, err := manager.badgeFor(r, owner)
			if err != nil {
				return nil, err
			}
			if badge != nil {
				badges[manager.name()] = *badge
			}
		}
		return badges, nil
	})

	return tabs, props, badges, nil
}

// isCombined reports whether the resource shows its record's form as the
// first of the managers' tabs.
func (pg *resourcePages[U]) isCombined() *bool {
	if combined, ok := pg.resource.(interface{ isCombinedWithFormTabs() bool }); ok && combined.isCombinedWithFormTabs() {
		return new(true)
	}

	return nil
}

// addTab adds entry's tab to tabs: a manager's own, or its group's, which
// the group's next manager joins.
func addTab(tabs []schema.RelationManagerTab, entry registeredManager) []schema.RelationManagerTab {
	tab := entry.manager.tab()
	group := entry.group
	switch {
	case group == nil:
		return append(tabs, tab)
	case len(tabs) > 0 && tabs[len(tabs)-1].Name == group.name && len(tabs[len(tabs)-1].Managers) > 0:
		tabs[len(tabs)-1].Managers = append(tabs[len(tabs)-1].Managers, tab)
		return tabs
	}

	return append(tabs, schema.RelationManagerTab{Name: group.name, Label: group.label, Icon: group.icon, Managers: []schema.RelationManagerTab{tab}})
}

// namespaced returns r with the query string of the table under namespace
// as the table's own: a manager's posts[page]=2&posts[filter][stage][]=draft
// is page=2&filter[stage][]=draft under posts. Every other key is left out.
func namespaced(r *web.Request, namespace string) *web.Request {
	inner := r.Clone(r.Context())
	inner.URL.RawQuery = namespacedQuery(r.URL.RawQuery, namespace)

	return r.WithHTTP(inner)
}

// namespacedQuery returns the query string of the table under namespace in
// query, as namespaced does a request's.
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

// table returns the manager's table, as its tab receives it: the manager's
// schema, with the header actions that the user may run, and the page of
// the owner's related records that r's query string asks for, with what
// the user may do to each. On the View page, the manager only reads: its
// rows offer the built-in View alone, and its header and toolbar nothing.
func (mp *managed[U]) table(r *web.Request, page recordPage) (schema.RelationManagerTable, error) {
	resource := mp.resource
	declared, err := resource.Declared(r)
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	readOnly := page == recordView
	declared.Table.HeaderActions = []schema.ActionItem{}
	if !readOnly {
		if declared.Table.HeaderActions, err = mp.headerSchema(r); err != nil {
			return schema.RelationManagerTable{}, err
		}
	}
	query := resource.Query(r)
	listing, err := resource.Index(r, query)
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	if err := mp.labelCells(r, listing.Records); err != nil {
		return schema.RelationManagerTable{}, err
	}
	table := schema.RelationManagerTable{
		Resource:      declared,
		OptionLabels:  schema.OptionLabels{},
		Records:       listing.Records,
		Can:           schema.RecordAbilities{},
		RecordActions: schema.RecordActionStates{},
		BulkActions:   schema.BulkActionNames{},
		Query:         query,
	}
	if summarizing, ok := resource.(summarizing); ok {
		if table.Summaries, err = summarizing.summaries(r, query, listing); err != nil {
			return schema.RelationManagerTable{}, err
		}
	}
	for _, row := range listing.Rows {
		key, err := resource.RouteKey(row)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		if table.Can[key], err = mp.abilities(r, row); err != nil {
			return schema.RelationManagerTable{}, err
		}
		states, err := mp.actionStates(r, mp.placed(placeRecord), row)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		if readOnly {
			maps := map[string]schema.RecordActionState{}
			if state, ok := states[string(bind.BuiltinView)]; ok {
				maps[string(bind.BuiltinView)] = state
			}
			states = maps
		}
		if !readOnly || len(states) > 0 {
			table.RecordActions[key] = states
		}
		if readOnly {
			continue
		}
		if table.BulkActions[key], err = mp.bulkNames(r, row); err != nil {
			return schema.RelationManagerTable{}, err
		}
	}
	if err := mp.imageURLs(r, &table.Records, table.Can); err != nil {
		return schema.RelationManagerTable{}, err
	}
	if readOnly {
		table.Resource.Table.RecordActions = viewOnly(table.Resource.Table.RecordActions)
		table.Resource.Table.ToolbarActions = []schema.ActionItem{}
		return table, nil
	}
	versions, err := mp.recordVersions(r, listing.Rows, hasEditableCells(declared.Table))
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	if value, ok := versions.Value(); ok {
		table.RecordVersions = &value
	}

	return table, nil
}

// viewOnly returns the built-in View among items, out of their groups.
func viewOnly(items []schema.ActionItem) []schema.ActionItem {
	kept := []schema.ActionItem{}
	for _, item := range items {
		switch {
		case item.Action != nil && item.Action.Name == string(bind.BuiltinView):
			kept = append(kept, item)
		case item.Group != nil:
			kept = append(kept, viewOnly(item.Group.Group)...)
		}
	}

	return kept
}

// header returns the manager's header actions that the user may run: Create
// for a user whom the related policy lets create a record, Export and
// Import for one whom it lets export and import, and Attach and Associate,
// which link the records that the user may update.
func (mp *managed[U]) header(r *web.Request) ([]bind.ActionItem, error) {
	var offered []bind.ActionItem
	for _, item := range mp.manager.headerActions() {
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
			allowed, err := isAllowed(mp.resource.(interface {
				authorizeTransfer(ctx context.Context, builtin bind.Builtin) error
			}).authorizeTransfer(r, item.Action.Builtin))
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

// headerSchema returns the header's actions as the page shows them: an
// Attach's and an Associate's modal holds a select of the records to link,
// labelled with the related records' plural label and searched by their
// title, whose options the action's own endpoint gives.
func (mp *managed[U]) headerSchema(r *web.Request) ([]schema.ActionItem, error) {
	offered, err := mp.header(r)
	if err != nil {
		return nil, err
	}
	shown, err := actionSchema(r, offered)
	if err != nil {
		return nil, err
	}
	declared, err := mp.resource.Declared(r)
	if err != nil {
		return nil, err
	}
	for i, item := range offered {
		picker := item.Action.Picker
		if picker == nil || declared.RecordTitleAttribute == nil {
			continue
		}
		relationship := &schema.Relationship{TitleAttribute: *declared.RecordTitleAttribute}
		if picker.Preload {
			relationship.Preload = new(true)
		}
		field := &schema.Select{
			FieldBase:    schema.FieldBase{Name: linkedField, Label: names.Title(mp.resource.Labels().In(r).PluralModelLabel), Required: true},
			Multiple:     new(true),
			Relationship: relationship,
		}
		component, err := schema.ComponentOf(schema.BuiltinComponent{Select: field})
		if err != nil {
			return nil, err
		}
		shown[i].Action.Schema = []schema.Component{component}
	}

	return shown, nil
}

// offersHeader reports whether the manager's header offers the user the
// action named name.
func (mp *managed[U]) offersHeader(r *web.Request, name string) (*bind.Action, error) {
	offered, err := mp.header(r)
	if err != nil {
		return nil, err
	}
	action, ok := findAction(offered, name)
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return action, nil
}

// offersRow reports whether the manager's rows have the action named name.
func (mp *managed[U]) offersRow(name string) error {
	if _, ok := findAction(mp.placed(placeRecord), name); !ok {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return nil
}

// relationStore creates a related record from the manager's create modal,
// POST {record}/relations/{relation}, with the owner's key filled in, then
// goes back to the page. A precognitive request validates the input and
// writes nothing.
func (pg *resourcePages[U]) relationStore(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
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
	if _, ok := precognitionOf(r); ok {
		return validateOnly(r, writes, func(r *web.Request) error {
			_, err := writes.Store(r)
			return err
		})
	}
	var record any
	if err := mp.transaction(r, func(r *web.Request) error {
		record, err = writes.Store(r)
		return err
	}); err != nil {
		return pg.failed(r, err)
	}
	if err := mp.modalToast(r, record, true); err != nil {
		return pg.failed(r, err)
	}

	return web.Back()
}

// relationEdit answers the record of the manager's edit modal, GET
// {record}/relations/{relation}/{related}, or of its View modal with
// ?operation=view, as JSON: its fields' values, with its version, the labels
// of its relationship selects' records, and for a record whose form is
// locked the form that locks it. The rows must offer the built-in Edit or
// View, whose abilities the record must allow.
func (pg *resourcePages[U]) relationEdit(r *web.Request) *web.Response {
	viewing := r.URL.Query().Get("operation") == string(schema.OperationView)
	page, name, ability := recordEdit, bind.BuiltinEdit, schema.RecordAbilityUpdate
	if viewing {
		page, name, ability = recordView, bind.BuiltinView, schema.RecordAbilityView
	}
	mp, err := pg.bindManager(r, page)
	if err != nil {
		return web.Fail(err)
	}
	if err := mp.offersRow(string(name)); err != nil {
		return web.Fail(err)
	}
	record, err := mp.resource.Find(r, r.PathValue("related"))
	if err != nil {
		return web.Fail(err)
	}
	if err := mp.resource.Authorize(r, ability, record); err != nil {
		return web.Fail(err)
	}
	attributes, err := mp.resource.Attributes(r, record)
	if err != nil {
		return web.Fail(err)
	}
	labels, err := mp.optionLabels(r, record)
	if err != nil {
		return web.Fail(err)
	}
	modal := map[string]any{"record": attributes, "optionLabels": labels}
	if !viewing {
		locked, err := lockedFormOf(r, mp.resource, record)
		if err != nil {
			return web.Fail(err)
		}
		if locked != nil {
			modal["lockedForm"] = locked
		}
	}

	return web.JSON(modal)
}

// relationUpdate saves a related record from the manager's edit modal,
// PATCH {record}/relations/{relation}/{related}, then goes back to the page.
// A save that another overtook goes back with the conflict to merge, as the
// edit page's does, and a precognitive request validates and writes
// nothing.
func (pg *resourcePages[U]) relationUpdate(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	if err := mp.offersRow(string(bind.BuiltinEdit)); err != nil {
		return web.Fail(err)
	}
	record, err := mp.resource.Find(r, r.PathValue("related"))
	if err != nil {
		return pg.failed(r, err)
	}
	writes, err := mp.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return pg.failed(r, err)
	}
	if _, ok := precognitionOf(r); ok {
		return validateOnly(r, writes, func(r *web.Request) error { return writes.Update(r, record) })
	}
	err = mp.transaction(mp.withEditWrite(r), func(r *web.Request) error { return writes.Update(r, record) })
	if conflict, ok := errors.AsType[*ConflictError](err); ok {
		inertia.Flash(r, "conflict", conflict.Conflict)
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

// modalToast sends the toast of a record that the manager's create modal,
// or else its edit modal, saved: the one that the manager's hook gives, or
// else the panel's "Created" or "Saved".
func (mp *managed[U]) modalToast(r *web.Request, record any, created bool) error {
	if hooks, ok := mp.resource.(savingHooks); ok {
		toast, ok, err := hooks.savedToast(r, record, created)
		if ok || err != nil {
			if toast != nil && err == nil {
				err = toast.Send(r)
			}
			return err
		}
	}
	message := "resources.saved"
	if created {
		message = "resources.created"
	}
	NewNotification(mp.panel.trans(r, message, nil)).Status(schema.StatusSuccess).send(r)

	return nil
}

// relationAction runs a row's action on a related record, POST
// {record}/relations/{relation}/{related}/actions/{action}, with the modal's
// input as the body, then goes back to the page: the built-in Delete
// deletes the record under the related policy's Delete, Detach and
// Dissociate unlink it from the owner under its Update, each on the record
// read and locked in the run's transaction, and goes back with a danger
// toast when it is refused or gone; any other action runs as a record's
// action does, under its own Authorize and the related policy's Update.
// Edit and View open the manager's modals, so a run of them, or of an
// action that the rows don't have, is a 404.
func (pg *resourcePages[U]) relationAction(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	action, ok := findAction(mp.placed(placeRecord), r.PathValue("action"))
	if !ok || action.Kind == bind.ActionURL || action.Builtin == bind.BuiltinEdit || action.Builtin == bind.BuiltinView {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	key := r.PathValue("related")
	message := map[bind.Builtin]string{
		bind.BuiltinDelete:  "resources.deleted",
		bind.BuiltinRestore: "resources.restored", bind.BuiltinForceDelete: "resources.force_deleted",
		bind.BuiltinDetach:     "relation_managers.detached",
		bind.BuiltinDissociate: "relation_managers.dissociated",
	}[action.Builtin]
	if message == "" {
		record, err := mp.resource.Find(r, key)
		if err != nil {
			return web.Fail(err)
		}
		if err := mp.offers(r, action, record); err != nil {
			return web.Fail(err)
		}
		pg.placeManaged(r, mp)
		return mp.runAction(r, action, key, record)
	}
	if _, ok := precognitionOf(r); ok {
		// A built-in's modal asks nothing, so it is valid once the record
		// offers it.
		record, err := mp.resource.Find(r, key)
		if err != nil {
			return web.Fail(err)
		}
		if err := mp.offers(r, action, record); err != nil {
			return web.Fail(err)
		}
		return prepared(r, nil)
	}
	// A built-in's refusal, as a missing record's, goes back with its toast,
	// as the resource's own writes do.
	err = db.Transaction(r, func(ctx context.Context) error {
		r := r.WithContext(ctx)
		record, err := mp.resource.Find(r, key)
		if err != nil {
			return err
		}
		locks, ok := mp.resource.(recordLocks)
		if !ok {
			return web.Errorf(http.StatusNotFound, "Not Found")
		}
		current, err := locks.lockRecord(r, record)
		if err != nil {
			return err
		}
		if err := mp.offers(r, action, current); err != nil {
			return err
		}
		return mp.runBuiltin(r, action, key, current)
	})
	if err != nil {
		return pg.failed(r, err)
	}
	if action.Builtin == bind.BuiltinDelete {
		if err := mp.deletedToast(r, key); err != nil {
			return web.Fail(err)
		}
	} else {
		NewNotification(pg.panel.trans(r, message, nil)).Status(schema.StatusSuccess).send(r)
	}

	return web.Back()
}

// runBuiltin runs a manager's built-in Delete, Detach or Dissociate on
// record, and dispatches its run's event.
func (mp *managed[U]) runBuiltin(r *web.Request, action *bind.Action, key string, record any) error {
	if action.Builtin == bind.BuiltinRestore || action.Builtin == bind.BuiltinForceDelete {
		return mp.runRecovery(r, action, record, "")
	}
	if action.Builtin == bind.BuiltinDelete {
		writes, ok := mp.resource.(ResourceWrites)
		if !ok {
			return auth.DenyAsNotFound()
		}
		return mp.deleteWithEvent(r, writes, record, action.Schema.Name, "")
	}
	unlinks, ok := mp.resource.(interface {
		unlink(ctx context.Context, builtin bind.Builtin, record any) error
	})
	if !ok {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := unlinks.unlink(r, action.Builtin, record); err != nil {
		return err
	}

	return event.Dispatch(r, ActionRan{Panel: panelOf(r), Resource: mp.resource.Labels().Slug, Key: key, Action: action.Schema.Name, Actor: auth.ID(r)})
}

// runAction runs a host's action on a manager's related record, as a
// record's own action runs, or queues it, as a record's queued action.
func (mp *managed[U]) runAction(r *web.Request, action *bind.Action, key string, record any) *web.Response {
	input, err := mp.prepare(r, action)
	if _, ok := precognitionOf(r); ok {
		return prepared(r, err)
	}
	if err != nil {
		return web.Fail(err)
	}
	slug := mp.resource.Labels().Slug
	if err := mp.throttle(r, action.RateLimit, slug+"|"+action.Schema.Name+"|"+key); err != nil {
		return web.Fail(err)
	}
	if isQueued(action) {
		return mp.queue(r, action, queuedRecord, []string{key}, nil)
	}
	r = mp.collectUndo(r, action)
	var result *bind.Result
	err = mp.runTransaction(r, mp.lockForRun(action), func(r *web.Request) error {
		current, err := mp.current(r, action, record, r.URL.Query())
		if err != nil {
			return err
		}
		before := snapshotOf(mp.resource, current)
		result, err = action.Handle(r, current, input)
		if err != nil {
			return err
		}
		return before.dispatch(r, current, slug, key, action.Schema.Name, "")
	})
	if err != nil {
		return mp.actionFailed(r, err)
	}

	return mp.respondWithUndo(r, action, result, key)
}

// relationBulkAction runs a toolbar action on the manager's selected
// records, POST {record}/relations/{relation}/bulk-actions/{action}, as a
// resource's bulk action runs, each record one of the owner's related ones
// within the related resource's scope.
func (pg *resourcePages[U]) relationBulkAction(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	pg.placeManaged(r, mp)

	return mp.bulkAction(r)
}

// relationLinkOptions answers the options of an Attach's or an Associate's
// select of the records to link, GET
// {record}/relations/{relation}/actions/{action}/fields/records/options?search=,
// as [{ "value", "label" }]: the records of the related resource's scope
// that the owner isn't related to yet, as the action narrows them, whose
// searched columns contain the search. Any other field is a 404.
func (pg *resourcePages[U]) relationLinkOptions(r *web.Request) *web.Response {
	if r.PathValue("field") != linkedField {
		return web.Abort(http.StatusNotFound)
	}
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	action, err := mp.linking(r)
	if err != nil {
		return web.Fail(err)
	}
	found, err := mp.linkable(r, action, strings.TrimSpace(r.URL.Query().Get("search")))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

// relationLink links the records that an Attach's or an Associate's modal
// chose, { "records": [key, …] }, to the owner, POST
// {record}/relations/{relation}/actions/{action}, in one transaction, then
// goes back to the page. No record, or one that the action may not link,
// is invalid input, and one that the related policy doesn't let the user
// update is refused.
func (pg *resourcePages[U]) relationLink(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	action, err := mp.linking(r)
	if err != nil {
		return web.Fail(err)
	}
	keys, err := linkedKeys(r)
	if err != nil {
		return web.Fail(err)
	}
	err = db.Transaction(r, func(ctx context.Context) error {
		r := r.WithContext(ctx)
		for _, key := range keys {
			if err := mp.link(r, action, key); err != nil {
				return err
			}
		}
		return nil
	})
	if err != nil {
		return pg.failed(r, err)
	}
	message := map[bind.Builtin]string{bind.BuiltinAttach: "relation_managers.attached", bind.BuiltinAssociate: "relation_managers.associated"}[action.Builtin]
	NewNotification(pg.panel.trans(r, message, nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}

// linking returns the manager's header action that the route names, an
// Attach or an Associate: a 404 for any other.
func (mp *managed[U]) linking(r *web.Request) (*bind.Action, error) {
	action, ok := findAction(mp.manager.headerActions(), r.PathValue("action"))
	if !ok || action.Picker == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return action, nil
}

// linkedKeys returns the keys of the records that the request's records
// holds, as text, refusing a request that holds none.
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
		invalid.Add(linkedField, "The "+linkedField+" field is required.")
		return nil, &web.InputError{Fields: invalid}
	}

	return keys, nil
}

// linkable returns the options of action's select whose searched columns
// contain search.
func (mp *managed[U]) linkable(r *web.Request, action *bind.Action, search string) ([]schema.SelectOption, error) {
	links, ok := mp.resource.(linksRecords)
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return links.linkable(r, action, search)
}

// link links the record whose key is key to the owner, as action does,
// once it is one that the action may link and the related policy lets the
// user update it.
func (mp *managed[U]) link(r *web.Request, action *bind.Action, key string) error {
	links, ok := mp.resource.(linksRecords)
	if !ok {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	record, err := links.lockLinkable(r, action, key)
	if err != nil {
		return err
	}
	if record == nil {
		var invalid validation.Errors
		invalid.Add(linkedField, "The selected record is invalid.")
		return &web.InputError{Fields: invalid}
	}
	if err := mp.resource.Authorize(r, schema.RecordAbilityUpdate, record); err != nil {
		return err
	}
	if err := links.linkRecord(r, action.Builtin, record); err != nil {
		return err
	}
	routeKey, err := mp.resource.RouteKey(record)
	if err != nil {
		return err
	}

	return event.Dispatch(r, ActionRan{Panel: panelOf(r), Resource: mp.resource.Labels().Slug, Key: routeKey, Action: action.Schema.Name, Actor: auth.ID(r)})
}

// relationFieldOptions answers the options of a select of the manager's
// form that loads them, GET {record}/relations/{relation}/fields/{field}/options,
// as a resource's form's are.
func (pg *resourcePages[U]) relationFieldOptions(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}

	return mp.fieldOptions(r)
}

// linksRecords is a relation manager's resource, which links records to
// its owner and unlinks them.
type linksRecords interface {
	linkable(ctx context.Context, action *bind.Action, search string) ([]schema.SelectOption, error)
	lockLinkable(ctx context.Context, action *bind.Action, key string) (any, error)
	linkRecord(ctx context.Context, builtin bind.Builtin, record any) error
	unlink(ctx context.Context, builtin bind.Builtin, record any) error
}
