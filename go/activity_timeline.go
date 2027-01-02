package halogen

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/inertia"
	"go.laravel.com/pagination"
	"go.laravel.com/web"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// The event of a page's save, whose entry holds the page's path as its resource and no record.
const pageSaved = "page_saved"

// The event of a deleted record's files that their disk keeps.
const filesNotDeleted = "files_not_deleted"

// The event of a restore of an entry's earlier values.
const valuesRestored = "values_restored"

// A write's event, with the kind that its entry reads as.
type loggedWrite struct {
	event string
	kind  schema.ActivityKind
}

var writeEvents = []loggedWrite{
	{"created", schema.ActivityKindCreated}, {"updated", schema.ActivityKindUpdated}, {valuesRestored, schema.ActivityKindUpdated},
	{"deleted", schema.ActivityKindDeleted}, {filesNotDeleted, schema.ActivityKindDeleted}, {pageSaved, schema.ActivityKindUpdated},
}

var securityEvents = []string{
	"logged_in", "logged_out", "logged_out_for_inactivity", "login_expired", "password_reset", "password_changed",
	"other_devices_logged_out", "second_factor_failed", "second_factor_enabled", "second_factor_disabled",
	"recovery_codes_regenerated", "passkey_added", "passkey_removed", "email_change_requested", "email_changed", "email_change_reverted",
	"impersonation_started", "impersonation_stopped", "access_token_created", "access_token_revoked", "ai_client_authorized",
	"ai_client_revoked", "ai_scope_elevated", "account_deleted", "authorization_denied", "export_downloaded", "import_started",
	"import_finished", "import_failed", "import_cancelled",
}

func writeKindOf(event string) (schema.ActivityKind, bool) {
	at := slices.IndexFunc(writeEvents, func(w loggedWrite) bool { return w.event == event })
	if at < 0 {
		return "", false
	}

	return writeEvents[at].kind, true
}

type timelinePage struct {
	schema.ActivityPage
	scroll pagination.ScrollMetadata
}

func (t timelinePage) ScrollMetadata() pagination.ScrollMetadata { return t.scroll }

// The twenty most recent entries load once the View page asks for them, with a cursor of their own.
func (pg *resourcePages) activityTimeline(r *web.Request, key string, record any) *inertia.Prop {
	p, res := pg.panel, pg.resource
	subject := ActivityRecord{Panel: p.rowsPath(), Resource: res.logName(), Key: key}
	page := r.PageNamed("activity", 20)

	return inertia.Optional(func(ctx context.Context) (*inertia.Prop, error) {
		entries, err := p.activity.log.timeline(ctx, subject, page)
		if err != nil {
			return nil, err
		}
		projection, err := res.activityProjection(ctx)
		if err != nil {
			return nil, err
		}
		opens, err := res.openPages(ctx, record)
		if err != nil {
			return nil, err
		}
		offer, restoreURL, err := pg.timelineRestores(r, record)
		if err != nil {
			return nil, err
		}
		sources, err := p.restoredSources(ctx, entries.Items())
		if err != nil {
			return nil, err
		}
		shown := timelinePage{scroll: entries.ScrollMetadata()}
		var named []shownChange
		for _, stored := range entries.Items() {
			if p.isUncertain(stored) {
				continue
			}
			entry, err := p.activityEntry(ctx, stored, projection, opens)
			if err != nil {
				return nil, err
			}
			if offer != nil {
				if err := offer.mark(&entry, stored, restoreURL); err != nil {
					return nil, err
				}
			}
			if source, ok := sources[stored.RestoredFrom]; ok {
				entry.RestoredFrom = &source
			}
			shown.Data = append(shown.Data, entry)
			named = append(named, shownChanges(stored.Activity, entry.Changes)...)
		}
		if err := projection.name(ctx, named); err != nil {
			return nil, err
		}
		shown.IconNodes = icons.Of(shown.Data)

		return inertia.Scroll(shown), nil
	})
}

type activityProjection struct {
	label string
	// The form's inputs, whose passwords an entry of an earlier release may hold.
	inputs []bind.Input
	fields []schema.Component
	access bind.Access
	// Whether the reader may see the titles that the entries keep of the records.
	showsTitles bool
	actions     map[string]runLabel
	// The fields that a record page alone shows, each with its page.
	pageFields []pageField
	// The relation managers whose related records the reader lists, by their props.
	managers map[string]shownManager
	// The panel's content locales, a translatable field's change showing for each.
	locales []schema.ContentLocale
}

// A runLabel is what the log says of an action's runs: the past label that the action gives them, or else what the
// catalogs call its event, or else "Ran" with the trigger's label.
type runLabel struct {
	label string
	past  *string
}

func runLabelOf(action schema.Action) runLabel {
	return runLabel{label: action.Label, past: action.PastLabel}
}

func (p *panel) runLabel(ctx context.Context, event string, of runLabel) string {
	if of.past != nil {
		return *of.past
	}
	if label, _ := p.languages.translator.Lookup(ctx, messages.ActivityEvent+event); label != "" {
		return label
	}

	return p.trans(ctx, "activity.ran", map[string]string{"label": of.label})
}

type pageField struct {
	field schema.Component
	page  *recordPage
}

// What a reader may open of a record's pages: none when the record is gone, which leaves record nil.
type openPages struct {
	record any
	opens  func(page *recordPage) bool
}

func (o openPages) has(page *recordPage) bool {
	return o.opens != nil && o.opens(page)
}

func (r *resource) activityProjection(ctx context.Context) (*activityProjection, error) {
	declared, access, err := r.activitySchema(ctx)
	if err != nil {
		return nil, err
	}
	locales, _ := bind.ContentLocalesOf(ctx)
	pr := &activityProjection{label: r.Labels().In(ctx).ModelLabel, inputs: r.resolved.inputs, access: access, actions: map[string]runLabel{}, locales: locales.Available}
	pr.collect(declared.Form.Components)
	pr.labels(declared.Table.RecordActions)
	pr.labels(declared.Table.ToolbarActions)
	pr.labels(declared.Table.HeaderActions)
	for _, place := range []actionPlace{placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placePageHeaders, placeManagerHeaders} {
		actions, err := actionSchema(ctx, r.boundActions(place))
		if err != nil {
			return nil, err
		}
		pr.labels(actions)
	}
	pr.formLabels(ctx, r.boundFormActions())
	if err := pr.collectPages(ctx, r.recordPages()); err != nil {
		return nil, err
	}
	if pr.managers, err = r.shownManagers(ctx); err != nil {
		return nil, err
	}
	// A title that the resource words may read any field, so one that is hidden hides it.
	if column := r.resolved.titleColumn; r.titleFunc == nil && column != "" {
		pr.showsTitles = !pr.access.IsHidden(column)
	} else {
		pr.showsTitles = !pr.access.HidesAny()
	}

	return pr, nil
}

// A field that one of the record's pages hides from the reader stays out, whichever shows it.
func (pr *activityProjection) collectPages(ctx context.Context, pages []*recordPage) error {
	for _, page := range pages {
		form, access, err := page.activityForm(ctx)
		if err != nil {
			return err
		}
		pr.access = pr.access.Hiding(access)
		pr.inputs = append(slices.Clip(pr.inputs), page.inputs...)
		own := &activityProjection{}
		own.collect(form.Components)
		for _, field := range own.fields {
			name := bind.FieldOf(field)
			known := slices.ContainsFunc(pr.fields, func(c schema.Component) bool { return bind.FieldOf(c) == name }) ||
				slices.ContainsFunc(pr.pageFields, func(f pageField) bool { return bind.FieldOf(f.field) == name })
			if !known {
				pr.pageFields = append(pr.pageFields, pageField{field: field, page: page})
			}
		}
	}

	return nil
}

func (pg *schemaPage) activityProjection(ctx context.Context) (*activityProjection, error) {
	form, access, err := pg.activityForm(ctx)
	if err != nil {
		return nil, err
	}
	locales, _ := bind.ContentLocalesOf(ctx)
	pr := &activityProjection{label: pg.pageTitle(ctx), inputs: pg.inputs, access: access, actions: map[string]runLabel{}, locales: locales.Available}
	pr.collect(form.Components)
	actions, err := actionSchema(ctx, pg.boundHeader)
	pr.labels(actions)
	pr.formLabels(ctx, pg.formActions)
	return pr, err
}

// A page without a form has no changes to show, but the runs of its header's actions.
func actionsProjection(ctx context.Context, title string, header []bind.ActionItem) (*activityProjection, error) {
	actions, err := actionSchema(ctx, header)
	if err != nil {
		return nil, err
	}
	pr := &activityProjection{label: title, actions: map[string]runLabel{}}
	pr.labels(actions)
	return pr, nil
}

// A loggedPage is a page whose saves or header actions the log holds.
type loggedPage struct {
	path       string
	allows     func(ctx context.Context) error
	projection func(ctx context.Context) (*activityProjection, error)
}

func (p *panel) loggedPages() []loggedPage {
	var logged []loggedPage
	for _, page := range p.pages {
		if !page.unlogged && (page.submit != nil || len(page.boundHeader) > 0) {
			logged = append(logged, loggedPage{page.path(), page.allows, page.activityProjection})
		}
	}
	for _, page := range p.customPages {
		// Whether the user may open a page with a value is a question of each of its addresses.
		if len(page.bound) > 0 && len(page.values) == 0 {
			logged = append(logged, loggedPage{page.slug, page.authorize, func(ctx context.Context) (*activityProjection, error) {
				return actionsProjection(ctx, page.title(ctx), page.bound)
			}})
		}
	}
	for _, page := range p.dashboards {
		if len(page.boundActions) > 0 && !page.isHome() {
			logged = append(logged, loggedPage{strings.TrimPrefix(page.path(), "/"), page.authorize, func(ctx context.Context) (*activityProjection, error) {
				return actionsProjection(ctx, message(ctx, page.title, page.titleKey), page.boundActions)
			}})
		}
	}

	return logged
}

// The actions whose runs name no resource and no page: the menus', the interfaces', the factor providers' and those of
// the home dashboard, which has no path.
func (p *panel) ownActionLabels(ctx context.Context) (map[string]runLabel, error) {
	own := slices.Concat(
		slices.Collect(maps.Values(p.shell.menuActions)), slices.Collect(maps.Values(p.tenantOptions.menuActions)),
		p.ai.boundActions, slices.Concat(slices.Collect(maps.Values(p.factorActions))...),
	)
	for _, page := range p.dashboards {
		if page.isHome() {
			own = append(own, bind.Actions(page.boundActions)...)
		}
	}
	labels := map[string]runLabel{}
	for _, action := range own {
		shown, err := shownAction(ctx, action)
		if err != nil {
			return nil, err
		}
		labels[action.Schema.Name] = runLabelOf(shown)
	}

	return labels, nil
}

func (p *panel) isProfile(path string) bool {
	return p.profile != nil && p.profile.path() == path
}

func (pr *activityProjection) labels(items []schema.ActionItem) {
	for _, item := range items {
		if item.Group != nil {
			pr.labels(item.Group.Group)
		} else if item.Action != nil {
			pr.actions[item.Action.Name] = runLabelOf(*item.Action)
		}
	}
}

func (pr *activityProjection) formLabels(ctx context.Context, actions []bind.FormAction) {
	for _, action := range actions {
		if _, ok := pr.actions[action.Schema.Name]; !ok {
			shown := action.Schema.Action
			if action.Words != nil {
				action.Words(ctx, &shown)
			}
			pr.actions[action.Schema.Name] = runLabelOf(shown)
		}
	}
}

func (pr *activityProjection) collect(components []schema.Component) {
	for _, c := range components {
		if name := bind.FieldOf(c); name != "" {
			// Of two fields that write one column, each on a page of its own, the edit page's tells of its changes.
			at := slices.IndexFunc(pr.fields, func(other schema.Component) bool { return bind.FieldOf(other) == name })
			if at < 0 {
				pr.fields = append(pr.fields, c)
			} else if isHiddenOnEdit(pr.fields[at]) {
				pr.fields[at] = c
			}
			continue
		}
		var children []schema.Component
		if json.Unmarshal(c.Props["children"], &children) == nil {
			pr.collect(children)
		}
	}
}

func isHiddenOnEdit(c schema.Component) bool {
	var operations []schema.Operation
	return json.Unmarshal(c.Props["hiddenOn"], &operations) == nil && slices.Contains(operations, schema.OperationEdit)
}

// What the relation managers linked and what an action changed beyond the form's fields follows the form's changes under its own label, which no field's
// access hides.
func (pr *activityProjection) changes(changes []FieldChange, opens openPages) []schema.ActivityChange {
	old, current := schema.ResourceRecord{}, schema.ResourceRecord{}
	var linked, reported []schema.ActivityChange
	for _, change := range recordedChanges(pr.inputs, changes) {
		if isLinked(change) {
			if manager, ok := pr.managers[change.Field]; ok && manager.isVisibleOn(opens.record) {
				linked = append(linked, schema.ActivityChange{Field: change.Field, Label: manager.label, Old: change.Old, New: change.New})
			}
			continue
		}
		if change.Label != "" {
			reported = append(reported, masking(schema.ActivityChange{Field: change.Field, Label: change.Label, Old: change.Old, New: change.New}))
			continue
		}
		old[change.Field] = change.Old
		current[change.Field] = change.New
	}
	pr.access.Hide(old)
	pr.access.Hide(current)
	fields := pr.fields
	for _, field := range pr.pageFields {
		if opens.has(field.page) {
			fields = append(slices.Clip(fields), field.field)
		}
	}

	for _, field := range fields {
		name := bind.FieldOf(field)
		if input, ok := bind.InputAt(pr.inputs, name); ok && old[name] != nil && current[name] != nil {
			old[name], current[name] = inForm(field, input, old[name]), inForm(field, input, current[name])
		}
	}
	shown := activityChanges(fields, old, current, pr.locales)
	for i := range shown {
		if _, input, ok := bind.Find(pr.inputs, shown[i].Field); ok && shown[i].Component != nil {
			shown[i].ItemKeys = itemKeysOf(*shown[i].Component, input, shown[i].Field)
		}
	}

	return slices.Concat(shown, linked, reported)
}

// The pages of record that the reader may open, which their policy lets them view.
func (r *resource) openPages(ctx context.Context, record any) (openPages, error) {
	if record == nil || len(r.recordPages()) == 0 {
		return openPages{record: record}, nil
	}
	allowed, err := isAllowed(r.authorize(ctx, schema.RecordAbilityView, record))
	if err != nil || !allowed {
		return openPages{record: record}, err
	}

	return openPages{record, func(page *recordPage) bool { return page.opens(ctx, record) }}, nil
}

func (r *resource) activitySchema(ctx context.Context) (schema.Resource, bind.Access, error) {
	access, err := r.readerAccess(ctx, logReader)
	if err != nil {
		return schema.Resource{}, bind.Access{}, err
	}
	declared := r.resolved.declared
	if declared.Table.RecordActions, err = actionSchema(ctx, r.resolved.actions.bound[placeRecord]); err != nil {
		return schema.Resource{}, bind.Access{}, err
	}
	if declared.Table.ToolbarActions, err = actionSchema(ctx, r.resolved.actions.bound[placeToolbar]); err != nil {
		return schema.Resource{}, bind.Access{}, err
	}
	added, err := r.additions(ctx)
	if err != nil {
		return schema.Resource{}, bind.Access{}, err
	}
	declared.Table.RecordActions = append(declared.Table.RecordActions, added.RecordActions...)
	declared.Table.ToolbarActions = append(declared.Table.ToolbarActions, added.ToolbarActions...)
	declared.Table.Columns = slices.Concat(declared.Table.Columns, added.Columns)
	form, err := bind.Adjust(ctx, r.resolved.adjustments, declared.Form)
	declared.Form = access.Form(form)
	return declared, access, err
}

func (pg *schemaPage) activityForm(ctx context.Context) (schema.Form, bind.Access, error) {
	access, err := bind.ResolveAccess(ctx, pg.inputs)
	if err != nil {
		return schema.Form{}, bind.Access{}, err
	}
	entries, err := bind.ResolveEntryAccess(ctx, pg.entries)
	if err != nil {
		return schema.Form{}, bind.Access{}, err
	}
	access = access.Hiding(entries)
	form, err := bind.Adjust(ctx, pg.adjustments, pg.declared)

	return access.Form(form), access, err
}

func activityChanges(fields []schema.Component, old, current schema.ResourceRecord, locales []schema.ContentLocale) []schema.ActivityChange {
	var shown []schema.ActivityChange
	for _, c := range fields {
		name := bind.FieldOf(c)
		if old[name] == nil || current[name] == nil {
			continue
		}
		if bind.EditsRelated(c) {
			shown = append(shown, changesOfRelated(c, old[name], current[name])...)
			continue
		}
		var label string
		if json.Unmarshal(c.Props["label"], &label) != nil {
			label = name
		}
		field := masking(schema.ActivityChange{Field: name, Label: label, Old: old[name], New: current[name], Component: &c})
		if field.Masked == nil && sameItems(c, field.Old, field.New) {
			continue
		}
		if field.Masked == nil && len(locales) > 0 && string(c.Props["translatable"]) == "true" {
			shown = append(shown, changesInLocales(field, locales)...)
			continue
		}
		shown = append(shown, field)
	}
	return shown
}

// A secret's change shows that it changed, and none of its values.
func masking(change schema.ActivityChange) schema.ActivityChange {
	if bytes.Equal(change.Old, masked) || bytes.Equal(change.New, masked) {
		change.Masked = new(true)
		change.Old, change.New, change.Component = jsontext.Value("null"), jsontext.Value("null"), nil
	}

	return change
}

// A translatable field's change is one for each content locale whose value the write changed, named after the locale,
// as summary.vi, and shown as a field of that locale alone. The field's rule on who sees it holds for every locale.
func changesInLocales(change schema.ActivityChange, locales []schema.ContentLocale) []schema.ActivityChange {
	var was, is map[string]jsontext.Value
	_ = json.Unmarshal(change.Old, &was)
	_ = json.Unmarshal(change.New, &is)
	component := *change.Component
	component.Props = maps.Clone(component.Props)
	delete(component.Props, "translatable")
	delete(component.Props, "requiredLocales")
	valueIn := func(values map[string]jsontext.Value, code string) jsontext.Value {
		if value, ok := values[code]; ok {
			return value
		}
		return jsontext.Value("null")
	}
	var changed []schema.ActivityChange
	for _, locale := range locales {
		old, current := valueIn(was, locale.Code), valueIn(is, locale.Code)
		if bytes.Equal(old, current) {
			continue
		}
		changed = append(changed, schema.ActivityChange{
			Field: change.Field + "." + locale.Code, Label: change.Label + " (" + locale.Label + ")", Old: old, New: current, Component: &component,
		})
	}
	return changed
}

// The fields of a related record that a save of the form changed, each named after the relationship.
func changesOfRelated(layout schema.Component, old, current jsontext.Value) []schema.ActivityChange {
	var relationship schema.LayoutRelationship
	var children []schema.Component
	was, is := schema.ResourceRecord{}, schema.ResourceRecord{}
	if json.Unmarshal(layout.Props["relationship"], &relationship) != nil || json.Unmarshal(layout.Props["children"], &children) != nil ||
		json.Unmarshal(old, &was) != nil || json.Unmarshal(current, &is) != nil {
		return nil
	}
	related := &activityProjection{}
	related.collect(children)
	if was == nil {
		was = schema.ResourceRecord{}
	}
	for _, field := range related.fields {
		if name := bind.FieldOf(field); was[name] == nil {
			was[name] = jsontext.Value("null")
		}
	}
	var changed []schema.ActivityChange
	for _, change := range activityChanges(related.fields, was, is, nil) {
		if change.Masked == nil && bytes.Equal(change.Old, change.New) {
			continue
		}
		change.Field = relationship.Name + "." + change.Field
		change.Label = relationship.Label + ": " + change.Label
		changed = append(changed, change)
	}

	return changed
}

// A client shows by its name, never its token.
func activityOrigin(origin Origin) *schema.ActivityOrigin {
	if !slices.Contains([]schema.ActivityOriginKind{schema.ActivityOriginKindMCP, schema.ActivityOriginKindAPI, schema.ActivityOriginKindAssistant, schema.ActivityOriginKindImpersonation}, origin.Kind) {
		return nil
	}

	return &schema.ActivityOrigin{Kind: origin.Kind, Client: optional.Of(origin.Client), Conversation: optional.Of(origin.Conversation)}
}

func (p *panel) wordedFactor(ctx context.Context, d FieldChange) jsontext.Value {
	for _, factor := range []string{appFactor + ".label", emailFactor + ".label", passkeyFactor + ".label", "recovery_code"} {
		if d.Field == "factor" && string(d.New) == strconv.Quote(strings.TrimSuffix(factor, ".label")) {
			worded, _ := json.Marshal(p.trans(ctx, "auth.multi_factor."+factor, nil))
			return worded
		}
	}

	return d.New
}

func (p *panel) activityEntry(ctx context.Context, stored storedActivity, pr *activityProjection, opens openPages) (schema.ActivityEntry, error) {
	e := schema.ActivityEntry{ID: stored.id, Event: stored.Event, Origin: activityOrigin(stored.Origin), Resource: optional.Of(stored.Resource), RecordKey: optional.Of(stored.RecordKey), CreatedAt: stored.createdAt.UTC().Format(time.RFC3339Nano)}
	if stored.user != nil {
		actor, err := p.panelUser(ctx, stored.user)
		if err != nil {
			return e, err
		}
		e.Actor = &actor
	}
	if e.Origin != nil && stored.impersonator != nil {
		impersonator, err := p.panelUser(ctx, stored.impersonator)
		if err != nil {
			return e, err
		}
		e.Origin.Impersonator = &impersonator.Name
	}
	isSecurity := stored.RecordKey == "" && slices.Contains(securityEvents, stored.Event)
	if pr != nil && !isSecurity {
		e.Changes = pr.changes(stored.Changes, opens)
	}
	kind, isWrite := writeKindOf(stored.Event)
	switch {
	case isWrite:
		e.Kind = kind
		e.Label = p.trans(ctx, messages.ActivityEvent+stored.Event, nil)
	case isSecurity:
		e.Kind = schema.ActivityKindSecurity
		e.Label = p.trans(ctx, messages.ActivityEvent+stored.Event, nil)
		for _, d := range stored.Changes {
			e.Changes = append(e.Changes, schema.ActivityChange{Field: d.Field, Label: p.trans(ctx, "activity.detail."+d.Field, nil), Old: jsontext.Value("null"), New: p.wordedFactor(ctx, d)})
		}
	default:
		e.Kind = schema.ActivityKindAction
		if pr != nil {
			if ran, ok := pr.actions[stored.Event]; ok {
				e.Label = p.runLabel(ctx, stored.Event, ran)
			}
		}
		if e.Label == "" {
			e.Label, _ = p.languages.translator.Lookup(ctx, messages.ActivityEvent+stored.Event)
		}
		if e.Label == "" {
			e.Label = bind.Field{Column: strings.ReplaceAll(stored.Event, "-", "_")}.Label()
		}
		if stored.Batch != "" {
			e.Kind = schema.ActivityKindBulkAction
			e.BatchSize = &stored.batchSize
		}
	}
	return e, nil
}
