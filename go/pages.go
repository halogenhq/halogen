package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"maps"
	"net/http"
	"slices"
	"strconv"
	"time"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The Inertia pages of a resource, by the names that the contract's pages
// give them.
const (
	pageIndex  = "Halogen/Resources/Index"
	pageCreate = "Halogen/Resources/Create"
	pageEdit   = "Halogen/Resources/Edit"
	pageView   = "Halogen/Resources/View"
)

// resourcePages answers a resource's routes in a panel.
type resourcePages[U auth.Authenticatable] struct {
	panel    *Panel[U]
	resource AnyResource
	// manager is the relation manager whose resource of an owner's related
	// records resource is, nil for a resource's own pages.
	manager relationManaging
}

// index answers the resource's list: the page of records that the query
// string asks for, with what the user may do with each, and for a simple
// resource the modal that creates and edits its records, which the list
// asks for as it opens, or at once when the URL names it with ?create or
// ?edit={key}.
func (pg *resourcePages[U]) index(r *web.Request) *web.Response {
	resource := pg.resource
	if err := resource.AuthorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	query := resource.Query(r)
	listing, err := resource.Index(r, query)
	if err != nil {
		return web.Fail(err)
	}
	can := schema.RecordAbilities{}
	recordActions, bulkActions := schema.RecordActionStates{}, schema.BulkActionNames{}
	for _, row := range listing.Rows {
		key, err := resource.RouteKey(row)
		if err != nil {
			return web.Fail(err)
		}
		if can[key], err = pg.abilities(r, row); err != nil {
			return web.Fail(err)
		}
		if recordActions[key], err = pg.actionStates(r, pg.placed(placeRecord), row); err != nil {
			return web.Fail(err)
		}
		if bulkActions[key], err = pg.bulkNames(r, row); err != nil {
			return web.Fail(err)
		}
	}
	if err := pg.imageURLs(r, &listing.Records, can); err != nil {
		return web.Fail(err)
	}
	versions, err := pg.recordVersions(r, listing.Rows)
	if err != nil {
		return web.Fail(err)
	}
	canCreate, err := pg.canCreate(r)
	if err != nil {
		return web.Fail(err)
	}
	page := schema.ResourcesIndexProps{
		Records:          listing.Records,
		Query:            query,
		Can:              can,
		CanCreate:        canCreate,
		ActionStates:     map[string]schema.RecordActionState{},
		RecordActions:    schema.NewNullable(recordActions),
		BulkActions:      schema.NewNullable(bulkActions),
		RecordVersions:   versions,
		HeaderActions:    []schema.ActionItem{},
		HeaderWidgets:    []schema.Widget{},
		FooterWidgets:    []schema.Widget{},
		FilterIndicators: listing.FilterIndicators,
	}
	resourceProp, err := pg.schemaProp(r)
	if err != nil {
		return web.Fail(err)
	}
	lazy := inertia.Props{"resource": resourceProp, "tabCounts": nil, "filters": nil}
	declared, err := resource.Declared(r)
	if err != nil {
		return web.Fail(err)
	}
	if slices.ContainsFunc(declared.Table.Tabs, func(tab schema.TableTab) bool { return tab.BadgeCount != nil && *tab.BadgeCount }) {
		lazy["tabCounts"] = inertia.Defer(resource.TabCounts)
	}
	if filters, ok := pg.filtersProp(r, declared.Table.Filters); ok {
		lazy["filters"] = filters
	}
	if resource.IsSimple() {
		page.Simple = new(true)
		lazy["recordModal"] = pg.recordModal(r)
	}

	return render(pageIndex, page, lazy)
}

// filtersProp returns the list's filters with the first options of each
// relationship filter that loads them with the page, within the related
// resource's scope, and false for a table without a relationship filter,
// whose filters the resource prop holds. A filter whose related records the
// user may not list offers none; one with more than its page holds searches
// them as the user types, starting from the first ones.
func (pg *resourcePages[U]) filtersProp(r *web.Request, filters []schema.Filter) (*inertia.Prop, bool) {
	options, ok := pg.resource.(ResourceOptions)
	if !ok || !slices.ContainsFunc(filters, func(filter schema.Filter) bool { return filter.Props["relationship"] != nil }) {
		return nil, false
	}

	return inertia.Lazy(func(ctx context.Context) ([]schema.Filter, error) {
		filled := make([]schema.Filter, len(filters))
		for i, filter := range filters {
			filled[i] = filter
			related, ok := options.FilterRelated(filter.Name)
			if !ok || !options.FilterPreloads(filter.Name) {
				continue
			}
			query := OptionsQuery{Limit: optionsLimit + 1}
			resource, err := pg.related(r, related)
			if isForbidden(err) {
				continue
			}
			if err != nil {
				return nil, err
			}
			query.Related = resource
			found, err := options.FilterOptions(ctx, filter.Name, query)
			if err != nil {
				return nil, err
			}
			filled[i] = withOptions(filter, found)
		}
		return filled, nil
	}), true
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

// recordModal returns the prop of a simple resource's modal: blank for a
// create, or the record that it edits.
func (pg *resourcePages[U]) recordModal(r *web.Request) *inertia.Prop {
	values := r.URL.Query()
	key, edits := values.Get("edit"), values.Has("edit")
	modal := func(context.Context) (schema.RecordModal, error) {
		blank := schema.RecordModal{OptionLabels: schema.OptionLabels{}, FileURLs: schema.FileURLs{}}
		if !edits {
			return blank, pg.resource.AuthorizeCreate(r)
		}
		record, err := pg.resource.Find(r, key)
		if err != nil {
			return blank, err
		}
		if err := pg.resource.Authorize(r, schema.RecordAbilityUpdate, record); err != nil {
			return blank, err
		}
		attributes, err := pg.resource.Attributes(r, record)
		if err != nil {
			return blank, err
		}
		blank.Record = &attributes
		if blank.LockedForm, err = lockedFormOf(r, pg.resource, record); err != nil {
			return blank, err
		}
		blank.OptionLabels, err = pg.optionLabels(r, record)
		if err != nil {
			return blank, err
		}
		canView, err := isAllowed(pg.resource.Authorize(r, schema.RecordAbilityView, record))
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
// none of.
func (pg *resourcePages[U]) create(r *web.Request) *web.Response {
	if pg.resource.IsSimple() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if _, err := pg.writes(r, nil, ""); err != nil {
		return web.Fail(err)
	}
	resourceProp, err := pg.schemaProp(r)
	if err != nil {
		return web.Fail(err)
	}
	formActions, err := pg.formActionStates(r, schema.OperationCreate, nil)
	if err != nil {
		return web.Fail(err)
	}

	return inertia.Render(pageCreate, inertia.Props{
		"resource":      resourceProp,
		"actionStates":  map[string]schema.RecordActionState{},
		"formActions":   formActions,
		"headerActions": []schema.ActionItem{},
		"optionLabels":  schema.OptionLabels{},
	})
}

// store creates a record from the form, with a toast that says so, and
// goes to its edit page, or back to the list of a simple resource.
func (pg *resourcePages[U]) store(r *web.Request) *web.Response {
	writes, err := pg.writes(r, nil, "")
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
	err = pg.transaction(r, func(r *web.Request) error {
		record, err = writes.Store(r)
		return err
	})
	if err != nil {
		return pg.failed(r, err)
	}
	pg.saved(r, "resources.notifications.created")
	if pg.resource.IsSimple() {
		return web.Back()
	}

	return pg.redirectToEdit(r, record)
}

// show answers a record's View page, which shows its form read-only.
func (pg *resourcePages[U]) show(r *web.Request) *web.Response {
	record, err := pg.resource.Find(r, r.PathValue("record"))
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.resource.Authorize(r, schema.RecordAbilityView, record); err != nil {
		return web.Fail(err)
	}
	attributes, err := pg.resource.Attributes(r, record)
	if err != nil {
		return web.Fail(err)
	}
	actionStates, err := pg.actionStates(r, pg.placed(placeViewHeader), record)
	if err != nil {
		return web.Fail(err)
	}
	optionLabels, err := pg.optionLabels(r, record)
	if err != nil {
		return web.Fail(err)
	}
	headerActions, err := actionSchema(r, pg.placed(placeViewHeader))
	if err != nil {
		return web.Fail(err)
	}
	resourceProp, err := pg.schemaProp(r)
	if err != nil {
		return web.Fail(err)
	}
	tabs, lazy, err := pg.managerProps(r, record, recordView)
	if err != nil {
		return web.Fail(err)
	}
	lazy["resource"] = resourceProp
	lazy["fileUrls"] = inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) { return pg.fileURLs(ctx, attributes, true) })
	props := schema.ResourcesViewProps{
		Record:                   attributes,
		OptionLabels:             schema.NewNullable(optionLabels),
		CanView:                  true,
		ActionStates:             actionStates,
		EntryURLs:                map[string]string{},
		HeaderActions:            headerActions,
		HeaderWidgets:            []schema.Widget{},
		FooterWidgets:            []schema.Widget{},
		RelationManagers:         tabs,
		RelationManagersCombined: pg.isCombined(),
	}
	if err := pg.viewEntries(r, record, &props, lazy); err != nil {
		return web.Fail(err)
	}

	return render(pageView, props, lazy)
}

// edit answers a record's edit page, which a simple resource has none of.
func (pg *resourcePages[U]) edit(r *web.Request) *web.Response {
	if pg.resource.IsSimple() {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	record, err := pg.resource.Find(r, r.PathValue("record"))
	if err != nil {
		return web.Fail(err)
	}
	if _, err := pg.writes(r, record, schema.RecordAbilityUpdate); err != nil {
		return web.Fail(err)
	}
	attributes, err := pg.resource.Attributes(r, record)
	if err != nil {
		return web.Fail(err)
	}
	actionStates, err := pg.actionStates(r, pg.placed(placeEditHeader), record)
	if err != nil {
		return web.Fail(err)
	}
	formActions, err := pg.formActionStates(r, schema.OperationEdit, record)
	if err != nil {
		return web.Fail(err)
	}
	canView, err := isAllowed(pg.resource.Authorize(r, schema.RecordAbilityView, record))
	if err != nil {
		return web.Fail(err)
	}
	optionLabels, err := pg.optionLabels(r, record)
	if err != nil {
		return web.Fail(err)
	}
	headerActions, err := actionSchema(r, pg.placed(placeEditHeader))
	if err != nil {
		return web.Fail(err)
	}
	fileURLs, err := pg.fileURLs(r, attributes, canView)
	if err != nil {
		return web.Fail(err)
	}
	resourceProp, err := pg.recordSchemaProp(r, record)
	if err != nil {
		return web.Fail(err)
	}
	tabs, lazy, err := pg.managerProps(r, record, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	lazy["resource"] = resourceProp
	entryURLs := map[string]string{}
	if err := pg.formEntries(r, record, schema.OperationEdit, attributes, entryURLs); err != nil {
		return web.Fail(err)
	}

	return render(pageEdit, schema.ResourcesEditProps{
		Record:                   attributes,
		CanView:                  canView,
		ActionStates:             actionStates,
		FormActions:              formActions,
		HeaderActions:            headerActions,
		HeaderWidgets:            []schema.Widget{},
		FooterWidgets:            []schema.Widget{},
		EntryURLs:                entryURLs,
		FileURLs:                 fileURLs,
		OptionLabels:             optionLabels,
		RelationManagers:         tabs,
		RelationManagersCombined: pg.isCombined(),
	}, lazy)
}

// optionLabels returns the labels of the records that record's
// relationship selects hold, which its form preloads, for a resource whose
// selects load their options.
func (pg *resourcePages[U]) optionLabels(r *web.Request, record any) (schema.OptionLabels, error) {
	options, ok := pg.resource.(ResourceOptions)
	if !ok {
		return schema.OptionLabels{}, nil
	}

	return options.OptionLabels(r, record)
}

// update writes the form to its record, with a toast that says so, and goes
// to the record's edit page, at its route key as the save leaves it, or
// back to the list of a simple resource. A save that another save overtook
// writes nothing, and goes back to its page with the conflict flash, which
// the form merges, and no toast.
func (pg *resourcePages[U]) update(r *web.Request) *web.Response {
	record, err := pg.resource.Find(r, r.PathValue("record"))
	if err != nil {
		return pg.failed(r, err)
	}
	writes, err := pg.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return pg.failed(r, err)
	}
	if _, ok := precognitionOf(r); ok {
		return validateOnly(r, writes, func(r *web.Request) error { return writes.Update(r, record) })
	}
	err = pg.transaction(r, func(r *web.Request) error { return writes.Update(r, record) })
	if conflict, ok := errors.AsType[*ConflictError](err); ok {
		inertia.Flash(r, "conflict", conflict.Conflict)
		return web.Back()
	}
	if err != nil {
		return pg.failed(r, err)
	}
	pg.saved(r, "resources.notifications.saved")
	if pg.resource.IsSimple() {
		return web.Back()
	}

	return pg.redirectToEdit(r, record)
}

// validateOnly answers a precognitive write, which write validates and
// stops, of a resource whose writes stop once the input is valid, and a
// 404 for any other resource's, which would write.
func validateOnly(r *web.Request, writes ResourceWrites, write func(r *web.Request) error) *web.Response {
	if _, ok := writes.(interface{ precognitive() }); !ok {
		return web.Abort(http.StatusNotFound)
	}

	return precognitive(write(r))
}

// failed answers a write that failed: invalid input as the framework answers
// it, and any other failure, such as a denial, a record that no longer
// exists or a server's error, by going back with a toast that says nothing
// was saved, rather than leaving the page for an error page. A precognitive
// request, which no page follows, gets the failure as it is.
func (pg *resourcePages[U]) failed(r *web.Request, err error) *web.Response {
	status := web.StatusOf(err)
	message := web.PublicMessage(r, err)
	_, precognitive := precognitionOf(r)
	tooMany, throttled := errors.AsType[*rate.TooManyAttemptsError](err)
	switch {
	case status == http.StatusUnprocessableEntity || precognitive:
		return web.Fail(err)
	case throttled:
		seconds := strconv.FormatInt(int64(max((tooMany.RetryAfter+time.Second-1)/time.Second, 1)), 10)
		NewNotification(pg.panel.trans(r, "actions.throttled.title", nil)).
			Body(pg.panel.trans(r, "actions.throttled.body", map[string]string{"seconds": seconds})).
			Status(StatusDanger).
			Send(r)
		return web.Back()
	case status == http.StatusNotFound:
		message = pg.panel.trans(r, "resources.missing", nil)
	case status >= http.StatusInternalServerError:
		r.Report(err)
		message = pg.panel.trans(r, "resources.failed", nil)
	}
	NewNotification(message).Status(StatusDanger).Send(r)

	return web.Back()
}

// transaction runs write in a database transaction in a panel with database
// transactions, unless the resource opts out of them, or else as it is.
func (pg *resourcePages[U]) transaction(r *web.Request, write func(r *web.Request) error) error {
	transactions := pg.panel.databaseTransactions
	if resource, ok := pg.resource.(interface{ databaseTransactions(panel bool) bool }); ok {
		transactions = resource.databaseTransactions(transactions)
	}
	if !transactions {
		return write(r)
	}

	return db.Transaction(r, func(ctx context.Context) error { return write(r.WithContext(ctx)) })
}

// schemaProp returns the resource's schema as the user sees it as a once
// prop, which the browser keeps from page to page under a key that changes
// with the schema: the list, the create and the record pages send the same
// schema, so a visit between them sends it once, and a user whose access
// changes gets the new one.
func (pg *resourcePages[U]) schemaProp(r *web.Request) (*inertia.Prop, error) {
	declared, err := pg.resource.Declared(r)
	if err != nil {
		return nil, err
	}

	return onceSchema(declared)
}

// recordSchemaProp returns the edit page's schema prop: the resource's
// schema, with the form that locks record when FormLockedFunc or its form's
// DisabledWhen locks it.
func (pg *resourcePages[U]) recordSchemaProp(r *web.Request, record any) (*inertia.Prop, error) {
	declared, err := pg.resource.Declared(r)
	if err != nil {
		return nil, err
	}
	locked, err := lockedFormOf(r, pg.resource, record)
	if err != nil {
		return nil, err
	}
	if locked != nil {
		declared.Form = *locked
	}

	return onceSchema(declared)
}

// lockedFormOf returns the form that locks record's edit page for the user
// on ctx, or nil when the resource's form doesn't lock it.
func lockedFormOf(ctx context.Context, resource AnyResource, record any) (*schema.Form, error) {
	locking, ok := resource.(interface {
		lockedForm(ctx context.Context, record any) (*schema.Form, error)
	})
	if !ok {
		return nil, nil
	}

	return locking.lockedForm(ctx, record)
}

// onceSchema returns declared as a once prop under a key that changes with
// it.
func onceSchema(declared schema.Resource) (*inertia.Prop, error) {
	encoded, err := json.Marshal(declared, json.Deterministic(true))
	if err != nil {
		return nil, err
	}

	return inertia.Once(declared).As("halogen.schema." + declared.Slug + "." + contentHash(encoded)), nil
}

// writes returns the resource's writes when the user may do ability with
// record, or create a record when record is nil: a 404 for a resource that
// writes nothing, and the policy's own denial, its status and message kept,
// for a user whom it denies.
func (pg *resourcePages[U]) writes(r *web.Request, record any, ability schema.RecordAbility) (ResourceWrites, error) {
	writes, ok := pg.resource.(ResourceWrites)
	if !ok {
		return nil, auth.DenyAsNotFound()
	}
	if record == nil {
		return writes, pg.resource.AuthorizeCreate(r)
	}

	return writes, pg.resource.Authorize(r, ability, record)
}

// canCreate reports whether the user may create a record of a resource that
// writes.
func (pg *resourcePages[U]) canCreate(r *web.Request) (bool, error) {
	if _, ok := pg.resource.(ResourceWrites); !ok {
		return false, nil
	}

	return isAllowed(pg.resource.AuthorizeCreate(r))
}

// abilities returns what the user may do with record in the list: view it,
// and update and delete it, for a resource that writes.
func (pg *resourcePages[U]) abilities(r *web.Request, record any) ([]schema.RecordAbility, error) {
	checked := []schema.RecordAbility{schema.RecordAbilityView}
	if _, ok := pg.resource.(ResourceWrites); ok {
		checked = append(checked, schema.RecordAbilityUpdate, schema.RecordAbilityDelete)
	}
	abilities := []schema.RecordAbility{}
	for _, ability := range checked {
		allowed, err := isAllowed(pg.resource.Authorize(r, ability, record))
		if err != nil {
			return nil, err
		}
		if allowed {
			abilities = append(abilities, ability)
		}
	}

	return abilities, nil
}

// recordVersions returns the version of each of rows that a toolbar action
// requiring versions may select, none when no toolbar action requires them.
func (pg *resourcePages[U]) recordVersions(r *web.Request, rows []any) (schema.Nullable[schema.RecordVersions], error) {
	locks, ok := pg.resource.(recordLocks)
	if !ok || !slices.ContainsFunc(bind.Actions(pg.placed(placeToolbar)), requiresVersion) {
		return schema.Nullable[schema.RecordVersions]{}, nil
	}
	versions := schema.RecordVersions{}
	for _, row := range rows {
		key, err := pg.resource.RouteKey(row)
		if err != nil {
			return schema.Nullable[schema.RecordVersions]{}, err
		}
		if versions[key], err = locks.recordVersion(r, row); err != nil {
			return schema.Nullable[schema.RecordVersions]{}, err
		}
	}

	return schema.NewNullable(versions), nil
}

// saved sends the toast of a save, message with the resource's model label.
func (pg *resourcePages[U]) saved(r *web.Request, message string) {
	label := pg.resource.Labels().ModelLabel
	NewNotification(upperFirst(pg.panel.trans(r, message, map[string]string{"label": label}))).Send(r)
}

// redirectToEdit goes to record's edit page.
func (pg *resourcePages[U]) redirectToEdit(r *web.Request, record any) *web.Response {
	key, err := pg.resource.RouteKey(record)
	if err != nil {
		return web.Fail(err)
	}

	return web.RedirectRoute(pg.panel.routeName(pg.resource.Labels().Slug, "edit"), routeParams(r, "record", key)...)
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
