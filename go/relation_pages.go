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
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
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

type recordPage int

const (
	recordEdit recordPage = iota
	recordView
)

const relationQuery = "relation"

const linkedField = "records"

const managerPrefix = "relationManager:"

type managed[U auth.Authenticatable] struct {
	*resourcePages[U]
	owner any
}

func (pg *resourcePages[U]) registeredManagers() []registeredManager {
	return pg.resource.relationManagers()
}

func (pg *resourcePages[U]) owner(r *web.Request, key string, page recordPage) (any, error) {
	record, err := pg.resource.find(r, key)
	if err != nil {
		return nil, err
	}
	ability := schema.RecordAbilityUpdate
	if page == recordView {
		ability = schema.RecordAbilityView
	}

	return record, pg.resource.authorize(r, ability, record)
}

func (pg *resourcePages[U]) relatedOf(r *web.Request, manager relationManaging) (anyResource, error) {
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

func (pg *resourcePages[U]) bindManager(r *web.Request, page recordPage) (*managed[U], error) {
	return pg.bindManagerNamed(r, r.PathValue("relation"), page)
}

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

func (pg *resourcePages[U]) boundTo(manager relationManaging, related anyResource, owner any) (*managed[U], error) {
	if !manager.isVisibleFor(owner) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	bound, err := manager.bind(related, owner)
	if err != nil {
		return nil, err
	}

	// The manager binds a copy of the panel's resource of R, of its users.
	return &managed[U]{resourcePages: &resourcePages[U]{panel: pg.panel, resource: bound.(resourceFor[U]), manager: manager}, owner: owner}, nil
}

// A manager's table is a lazy prop, unless it is eager or the URL opens its tab, and binds again as it resolves.
func (pg *resourcePages[U]) managerProps(r *web.Request, record any, page recordPage) ([]schema.RelationManagerTab, inertia.Props, *inertia.Prop, error) {
	tabs, props := []schema.RelationManagerTab{}, inertia.Props{}
	open := r.URL.Query().Get(relationQuery)
	key, err := pg.resource.routeKeyOf(record)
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
		allowed, err := isAllowed(related.authorizeViewAny(r))
		if err != nil {
			return nil, nil, nil, err
		}
		if !allowed || !manager.isVisibleFor(record) {
			continue
		}
		tabs = addTab(r.Context(), tabs, entry)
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
	prop := inertia.Defer(func(context.Context) (map[string]schema.NavigationBadge, error) {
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

	return tabs, props, prop, nil
}

func (pg *resourcePages[U]) isCombined() *bool {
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

	return append(tabs, schema.RelationManagerTab{Name: group.name, Label: group.label, Icon: group.icon, Managers: []schema.RelationManagerTab{tab}})
}

// posts[page]=2 is page=2 under posts, and every other key is left out.
func namespaced(r *web.Request, namespace string) *web.Request {
	inner := r.Clone(r.Context())
	inner.URL.RawQuery = namespacedQuery(r.URL.RawQuery, namespace)

	return r.WithHTTP(inner)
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

// On the View page a manager only reads, so its rows offer the built-in View alone.
func (mp *managed[U]) table(r *web.Request, page recordPage) (schema.RelationManagerTable, error) {
	resource := mp.resource
	declared, err := resource.declaredFor(r)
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
	query := resource.tableQuery(r)
	listing, err := resource.listRecords(r, query)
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
	if summarizing, ok := resource.(summarizing); ok && summarizes(declared.Table) {
		all, err := summarizing.allSummaries(r, query)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		shown, err := summarizing.pageSummaries(r, query, listing)
		if err != nil {
			return schema.RelationManagerTable{}, err
		}
		if all != nil {
			table.Summaries = &schema.TableSummaries{All: all, Page: shown}
		}
	}
	for _, row := range listing.Rows {
		key, err := resource.routeKeyOf(row)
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
	table.RecordIconNodes = recordIconNodes(listing.CellIcons, table.RecordActions)
	if readOnly {
		table.Resource.Table.RecordActions = viewOnly(table.Resource.Table.RecordActions)
		table.Resource.Table.ToolbarActions = []schema.ActionItem{}
		table.Resource.IconNodes = icons.Of(table.Resource)
		return table, nil
	}
	table.Resource.IconNodes = icons.Of(table.Resource)
	versions, err := mp.recordVersions(r, listing.Rows, hasEditableCells(declared.Table))
	if err != nil {
		return schema.RelationManagerTable{}, err
	}
	if value, ok := versions.Value(); ok {
		table.RecordVersions = &value
	}

	return table, nil
}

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

func (mp *managed[U]) headerSchema(r *web.Request) ([]schema.ActionItem, error) {
	offered, err := mp.header(r)
	if err != nil {
		return nil, err
	}
	shown, err := actionSchema(r, offered)
	if err != nil {
		return nil, err
	}
	declared, err := mp.resource.declaredFor(r)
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

func (mp *managed[U]) offersRow(name string) error {
	if _, ok := findAction(mp.placed(placeRecord), name); !ok {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return nil
}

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
		return validateOnly(r, func(r *web.Request) error {
			_, err := writes.store(r)
			return err
		})
	}
	var record any
	if err := mp.transaction(r, func(r *web.Request) error {
		record, err = writes.store(r)
		return err
	}); err != nil {
		return pg.failed(r, err)
	}
	if err := mp.modalToast(r, record, true); err != nil {
		return pg.failed(r, err)
	}

	return web.Back()
}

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
	record, err := mp.resource.find(r, r.PathValue("related"))
	if err != nil {
		return web.Fail(err)
	}
	if err := mp.resource.authorize(r, ability, record); err != nil {
		return web.Fail(err)
	}
	attributes, err := mp.resource.attributes(r, record)
	if err != nil {
		return web.Fail(err)
	}
	labels, err := mp.optionLabels(r, record)
	if err != nil {
		return web.Fail(err)
	}
	modal := map[string]any{"record": attributes, "optionLabels": labels}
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

func (pg *resourcePages[U]) relationUpdate(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	if err := mp.offersRow(string(bind.BuiltinEdit)); err != nil {
		return web.Fail(err)
	}
	record, err := mp.resource.find(r, r.PathValue("related"))
	if err != nil {
		return pg.failed(r, err)
	}
	writes, err := mp.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return pg.failed(r, err)
	}
	if _, ok := precognitionOf(r); ok {
		return validateOnly(r, func(r *web.Request) error { return writes.update(r, record) })
	}
	err = mp.transaction(mp.withEditWrite(r), func(r *web.Request) error { return writes.update(r, record) })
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

// Edit and View open the manager's modals, so a run of them is a 404.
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
		record, err := mp.resource.find(r, key)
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
		record, err := mp.resource.find(r, key)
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
		record, err := mp.resource.find(r, key)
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

func (mp *managed[U]) runBuiltin(r *web.Request, action *bind.Action, key string, record any) error {
	if action.Builtin == bind.BuiltinRestore || action.Builtin == bind.BuiltinForceDelete {
		return mp.runRecovery(r, action, record, "")
	}
	if action.Builtin == bind.BuiltinDelete {
		return mp.deleteWithEvent(r, mp.resource, record, action.Schema.Name, "")
	}
	if err := mp.resource.unlink(r, action.Builtin, record); err != nil {
		return err
	}

	return dispatchWrite(r, ActionRan{Panel: panelOf(r), Resource: mp.resource.Labels().Slug, Key: key, Action: action.Schema.Name, Actor: auth.ID(r)})
}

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

func (pg *resourcePages[U]) relationBulkAction(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	pg.placeManaged(r, mp)

	return mp.bulkAction(r)
}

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

func (mp *managed[U]) linking(r *web.Request) (*bind.Action, error) {
	action, ok := findAction(mp.manager.headerActions(), r.PathValue("action"))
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
		invalid.Add(linkedField, "The "+linkedField+" field is required.")
		return nil, &web.InputError{Fields: invalid}
	}

	return keys, nil
}

func (mp *managed[U]) linkable(r *web.Request, action *bind.Action, search string) ([]schema.SelectOption, error) {
	links, ok := mp.resource.(linksRecords)
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return links.linkable(r, action, search)
}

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
		return invalidRecord()
	}
	if err := mp.resource.authorize(r, schema.RecordAbilityUpdate, record); err != nil {
		return err
	}
	if err := links.linkRecord(r, action.Builtin, record); err != nil {
		// Another request may have attached the record since this one's
		// transaction read it.
		if action.Builtin == bind.BuiltinAttach && !action.Picker.AllowDuplicates && db.IsUniqueViolation(err) {
			return invalidRecord()
		}
		return err
	}
	routeKey, err := mp.resource.routeKeyOf(record)
	if err != nil {
		return err
	}

	return dispatchWrite(r, ActionRan{Panel: panelOf(r), Resource: mp.resource.Labels().Slug, Key: routeKey, Action: action.Schema.Name, Actor: auth.ID(r)})
}

func invalidRecord() error {
	var invalid validation.Errors
	invalid.Add(linkedField, "The selected record is invalid.")

	return &web.InputError{Fields: invalid}
}

func (pg *resourcePages[U]) relationFieldOptions(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}

	return mp.fieldOptions(r)
}

type linksRecords interface {
	linkable(ctx context.Context, action *bind.Action, search string) ([]schema.SelectOption, error)
	lockLinkable(ctx context.Context, action *bind.Action, key string) (any, error)
	linkRecord(ctx context.Context, builtin bind.Builtin, record any) error
	unlink(ctx context.Context, builtin bind.Builtin, record any) error
}
