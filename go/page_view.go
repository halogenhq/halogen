package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"

	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/itempasswords"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// Infolist sets what the resource's View page shows of a record, which
// build declares over the model's probe, in place of its form read-only:
//
//	resource.Infolist(func(p *models.Post) *entries.Infolist {
//		return entries.New(entries.NewTextEntry(&p.Title), form.NewSection("Activity").Lazy().Schema(…))
//	})
func (r *Resource[M, U]) Infolist(build func(p *M) *entries.Infolist) *Resource[M, U] {
	r.engine.infolist = resolvedOver(func(probe *bind.Probe, p *M) (bind.Infolist, error) { return build(p).BindInfolist(probe) })

	return r
}

type resourceEntries struct {
	infolist *bind.Infolist
	form     []bind.Entry
}

func (r *resource) bootEntries(probe *bind.Probe, form []bind.Entry) []error {
	r.resolved.entries.form = form
	if r.infolist == nil {
		return nil
	}
	infolist, err := r.infolist(probe)
	if err != nil {
		return []error{callsite.Within("its infolist", err)}
	}
	var problems []error
	offered := func(named reflect.Type) bool {
		_, inRecord := findActionOf(r.resolved.actions.bound[placeRecord], named)
		_, inHeader := findActionOf(r.resolved.actions.bound[placeViewHeader], named)
		return inRecord || inHeader
	}
	named := map[string]int{}
	for _, entry := range infolist.Entries {
		named[entry.Name]++
	}
	for _, entry := range infolist.Entries {
		if entry.OpensFiles && named[entry.Name] > 1 {
			problems = append(problems, fmt.Errorf("its infolist has two entries of %s, one of which opens its files: keep one", entry.Name))
		}
	}
	trends := map[string]bool{}
	for _, entry := range infolist.Entries {
		if entry.Trend != nil && trends[entry.Name] {
			problems = append(problems, fmt.Errorf("its infolist has two sparklines of %s: keep one, or give the other a name and its numbers with NewLoadedSparklineEntry", entry.Name))
		}
		trends[entry.Name] = trends[entry.Name] || entry.Trend != nil
		if entry.SuffixAction != nil && !offered(entry.SuffixAction) {
			problems = append(problems, fmt.Errorf("its infolist's %s entry shows the %s action, which isn't one of its record actions: add it to RecordActions or ViewHeaderActions", entry.Name, entry.SuffixAction))
		}
	}
	for _, adjustment := range infolist.Adjustments {
		for _, header := range adjustment.Header {
			if header.Named != nil && !offered(header.Named) {
				problems = append(problems, fmt.Errorf("its infolist's section shows the %s action in its header, which isn't one of its record actions: add it to RecordActions or ViewHeaderActions", header.Named))
			}
		}
	}
	r.resolved.entries.infolist = &infolist
	r.resolved.declared.Infolist = &infolist.Schema

	return problems
}

type recordEntries struct {
	values   map[string]jsontext.Value
	urls     map[string]string
	infolist *schema.Infolist
	lazy     []string
	icons    schema.IconNodes
}

type recordActions func(ctx context.Context, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error)

func (r *resource) recordEntries(ctx context.Context, record any, operation schema.Operation, suffix recordActions) (recordEntries, error) {
	shown := recordEntries{values: map[string]jsontext.Value{}, urls: map[string]string{}}
	infolist := r.resolved.entries.infolist
	if operation != schema.OperationView || infolist == nil {
		states, err := r.formStates(ctx, record, operation)
		shown.values, shown.urls = states.Values, states.URLs

		return shown, err
	}
	all := infolist.Entries
	hidden, err := r.refusedEntries(ctx, all, record)
	if err != nil {
		return shown, err
	}
	states, err := r.statesOf(ctx, record, all, hidden, operation, "")
	if err != nil {
		return shown, err
	}
	shown.values, shown.urls = states.Values, states.URLs
	adjustments, err := recordAdjustments(ctx, infolist.Adjustments, record, suffix)
	if err != nil {
		return shown, err
	}
	adjusted, err := bind.Adjust(ctx, adjustments, schema.Form{Columns: infolist.Schema.Columns, Components: infolist.Schema.Components})
	if err != nil {
		return shown, err
	}
	actions := map[string]schema.EntryAction{}
	for _, entry := range all {
		if hidden[entry.Name] || entry.SuffixAction == nil && entry.SuffixURLAction == nil {
			continue
		}
		action, err := suffix(ctx, "the "+entry.Name+" entry", entry.SuffixAction, entry.SuffixURLAction, record)
		if err != nil {
			return shown, err
		}
		if action != nil {
			actions[entry.Name] = *action
		}
	}
	components, err := bind.ShownComponents(adjusted.Components, hidden, actions)
	if err != nil {
		return shown, err
	}
	shown.infolist = &schema.Infolist{Columns: infolist.Schema.Columns, Components: components}
	shown.icons = icons.OfRecord(infolist.Icons, shown.values)
	if locales, ok := bind.ContentLocalesOf(ctx); ok && infolist.ShowsTranslations(ctx, hidden) {
		shown.infolist.Locales = &locales
	}
	for _, entry := range all {
		if entry.Lazy != "" && !slices.Contains(shown.lazy, entry.Lazy) {
			shown.lazy = append(shown.lazy, entry.Lazy)
		}
	}

	return shown, nil
}

func recordAdjustments(ctx context.Context, adjustments []bind.Adjustment, record any, resolve recordActions) ([]bind.Adjustment, error) {
	resolved := slices.Clone(adjustments)
	for _, adjustment := range adjustments {
		if adjustment.VisibleOn != nil && !adjustment.VisibleOn(record) {
			resolved = append(resolved, bind.Adjustment{Path: adjustment.Path, VisibleFor: &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}})
			continue
		}
		if len(adjustment.Header) == 0 {
			continue
		}
		header := []schema.SectionHeaderAction{}
		for _, action := range adjustment.Header {
			shown, err := resolve(ctx, "a section's header", action.Named, action.URL, record)
			if err != nil {
				return nil, err
			}
			if shown != nil {
				header = append(header, schema.SectionHeaderAction{Record: shown})
			}
		}
		resolved = append(resolved, bind.Adjustment{Path: adjustment.Path, Props: func(context.Context) (map[string]any, error) {
			return map[string]any{"headerActions": header}, nil
		}})
	}

	return resolved, nil
}

func (r *resource) lazyEntries(ctx context.Context, record any, section string) (schema.EntryStates, error) {
	if r.resolved.entries.infolist == nil {
		return schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}, nil
	}
	all := r.resolved.entries.infolist.Entries
	hidden, err := r.refusedEntries(ctx, all, record)
	if err != nil {
		return schema.EntryStates{}, err
	}

	states, err := r.statesOf(ctx, record, all, hidden, schema.OperationView, section)
	states.IconNodes = icons.OfRecord(r.resolved.entries.infolist.Icons, states.Values)

	return states, err
}

// formStates are what the entries of the form show of record on operation's page.
func (r *resource) formStates(ctx context.Context, record any, operation schema.Operation) (schema.EntryStates, error) {
	access, err := r.accessOn(ctx, pageReader, record)
	if err != nil {
		return schema.EntryStates{}, err
	}
	all := bind.WithoutMaximums(bind.Sharing(r.resolved.entries.form, operation), access.IsHidden)
	hidden, err := r.refusedEntries(ctx, all, record)
	if err != nil {
		return schema.EntryStates{}, err
	}
	states, err := r.statesOf(ctx, record, all, hidden, operation, "")
	if err != nil {
		return states, err
	}
	access.HideEntries(states)

	return states, bind.KeepFields(states.Values, all, r.resolved.inputs, access, operation)
}

// The relationships and the aggregates that the entries show are loaded first.
func (r *resource) statesOf(ctx context.Context, record any, all []bind.Entry, hidden map[string]bool, operation schema.Operation, section string) (schema.EntryStates, error) {
	states := schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}
	var shown []bind.Entry
	for _, entry := range all {
		if entry.Lazy == section && !hidden[entry.Name] && !entry.IsHiddenOn(operation) {
			shown = append(shown, entry)
		}
	}
	if len(shown) == 0 {
		return states, nil
	}
	if !readRecord(all) {
		if err := r.loadEntries(ctx, []any{record}, shown); err != nil {
			return states, err
		}
	}

	states, err := entryStates(ctx, record, bind.WithoutMaximums(shown, func(column string) bool { return hidden[column] }))
	if err != nil {
		return states, err
	}

	if err := itempasswords.HideForEntries(r.resolved.inputs, shown, states.Values); err != nil {
		return states, err
	}

	return states, writePeeks(ctx, states.Values, shown, record)
}

// Whether a VisibleFunc of entries reads the record, so that what they show of its relationships loads first.
func readRecord(entries []bind.Entry) bool {
	return slices.ContainsFunc(entries, func(entry bind.Entry) bool { return entry.VisibleOn != nil })
}

// refusedEntries is hiddenEntries on the View page, where a VisibleFunc reads the relationships and the aggregates that
// the infolist shows, whichever of its entries the user sees.
func (r *resource) refusedEntries(ctx context.Context, all []bind.Entry, record any) (map[string]bool, error) {
	if readRecord(all) {
		if err := r.loadEntries(ctx, []any{record}, all); err != nil {
			return nil, err
		}
	}

	return hiddenEntries(ctx, all, record)
}

// loadViewed loads into records what a VisibleFunc reads of a record on the View page: what the infolist shows, and for
// listed ones the related records that find loads for the form. It answers which records lack a relationship that the
// infolist shows: the user may not list the related resource, or the record names one that they don't reach.
func (r *resource) loadViewed(ctx context.Context, records []any, listed bool) ([]bool, error) {
	if listed && !r.isStored() {
		if err := r.loadRelatedValues(ctx, relatedLoad{records: records, listed: true}); err != nil {
			return nil, err
		}
	}
	lacking := make([]bool, len(records))
	if r.resolved.entries.infolist == nil {
		return lacking, nil
	}
	entries := r.resolved.entries.infolist.Entries
	if err := r.loadEntries(ctx, records, entries); err != nil {
		return nil, err
	}
	for _, relation := range relationsOf(entries) {
		_, allowed, err := listedResource(ctx, relation)
		if err != nil {
			return nil, err
		}
		for i, record := range records {
			if lacking[i] = lacking[i] || !allowed; lacking[i] || relation.Kind != "belongs_to" {
				continue
			}
			if !reflect.ValueOf(record).Elem().FieldByIndex(relation.Index).IsZero() {
				continue
			}
			key, err := model.RouteKey(record, relation.ForeignKey)
			if err != nil {
				return nil, err
			}
			lacking[i] = !reflect.ValueOf(key).IsZero()
		}
	}

	return lacking, nil
}

// loadEntries loads the relationships and the aggregates that entries show into records, each in one query.
func (r *resource) loadEntries(ctx context.Context, records []any, entries []bind.Entry) error {
	var aggregates []bind.Aggregate
	for _, entry := range entries {
		if entry.Aggregate != nil {
			aggregates = append(aggregates, *entry.Aggregate)
		}
	}
	if err := r.loadRelations(ctx, records, relationsOf(entries)); err != nil {
		return err
	}

	return r.entryAggregates(ctx, records, aggregates)
}

func relationsOf(entries []bind.Entry) []bind.Relation {
	var relations []bind.Relation
	for _, entry := range entries {
		for _, relation := range entry.Relations {
			if !slices.ContainsFunc(relations, func(known bind.Relation) bool { return known.Name == relation.Name }) {
				relations = append(relations, relation)
			}
		}
	}

	return relations
}

// listedResource is the panel's resource of relation's records, nil for a model without one, and whether the user may
// list them.
func listedResource(ctx context.Context, relation bind.Relation) (*resource, bool, error) {
	panel, _ := ctx.Value(panelKey{}).(*panel)
	if panel == nil {
		return nil, true, nil
	}
	related, ok := panel.resourceOf(bind.RecordOf(relation.Related))
	if !ok {
		return nil, true, nil
	}
	allowed, err := isAllowed(related.authorizeViewAny(ctx))

	return related, allowed, err
}

// askingRelated has a related record's own policy decide its private files, asked once for each and only where an entry
// shows one.
func askingRelated(ctx context.Context) context.Context {
	panel, _ := ctx.Value(panelKey{}).(*panel)
	if panel == nil {
		return ctx
	}

	return files.AskingRelated(ctx, func(record any) func() (bool, error) {
		element := reflect.ValueOf(record).Elem()
		model := bind.RecordOf(element.Type())
		related, ok := panel.resourceOf(model)
		if !ok {
			return nil
		}
		if model != element.Type() {
			record = element.FieldByName(model.Name()).Addr().Interface()
		}
		return func() (bool, error) { return isAllowed(related.authorize(ctx, schema.RecordAbilityView, record)) }
	})
}

func entryStates(ctx context.Context, record any, shown []bind.Entry) (schema.EntryStates, error) {
	states := schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}
	ctx = askingRelated(ctx)
	attributes, err := wire.Record(record)
	if err != nil {
		return states, err
	}
	for _, entry := range shown {
		state := entry.State
		if entry.Trend != nil {
			state = trendState(*entry.Trend)
		}
		value, err := state(ctx, record, attributes)
		if err != nil {
			return states, err
		}
		encoded, err := json.Marshal(value)
		if err != nil {
			return states, fmt.Errorf("halogen: the %s entry's state: %w", entry.Name, err)
		}
		states.Values[entry.Name] = encoded
		if entry.URL != nil {
			location, err := entry.URL(ctx, record)
			if err != nil {
				return states, err
			}
			if location != "" {
				states.URLs[entry.Name] = location
			}
		}
	}

	if err := errors.Join(bind.WriteEntryMaxValues(states.Values, shown, record, attributes), bind.WriteEntryCurrencies(states.Values, shown, record), bind.WriteEntryStates(ctx, states.Values, shown, record)); err != nil {
		return states, err
	}

	return states, bind.TranslateRecord(ctx, record, states.Values, bind.TranslatableEntries(shown))
}

func (r *resource) modalContent(ctx context.Context, content *bind.Infolist, record any) (*schema.EntryStates, error) {
	hidden, err := hiddenEntries(ctx, content.Entries, record)
	if err != nil {
		return nil, err
	}
	var shown []bind.Entry
	for _, entry := range content.Entries {
		if !hidden[entry.Name] {
			shown = append(shown, entry)
		}
	}
	states, err := entryStates(ctx, record, bind.WithoutMaximums(shown, func(column string) bool { return hidden[column] }))
	if err != nil {
		return nil, err
	}
	states.IconNodes = icons.OfRecord(content.Icons, states.Values)

	return &states, itempasswords.HideForEntries(r.resolved.inputs, shown, states.Values)
}

// Loaded records keep to their resource's scope and policy; a model without a resource in the panel loads whole.
func (r *resource) loadRelations(ctx context.Context, records []any, relations []bind.Relation) error {
	var loaded, denied []bind.Relation
	scoped := map[string]*resource{}
	for _, relation := range relations {
		related, allowed, err := listedResource(ctx, relation)
		if err != nil {
			return err
		}
		if !allowed {
			denied = append(denied, relation)
			continue
		}
		if related != nil {
			scoped[relation.Name] = related
		}
		loaded = append(loaded, relation)
	}
	if len(loaded) > 0 && len(records) > 0 {
		names := make([]string, len(loaded))
		for i, relation := range loaded {
			names[i] = relation.Name
		}
		if err := r.model.LoadMissing(ctx, records, names...); err != nil {
			return err
		}
	}
	fields := func(relation bind.Relation) []reflect.Value {
		held := make([]reflect.Value, len(records))
		for i, record := range records {
			held[i] = reflect.ValueOf(record).Elem().FieldByIndex(relation.Index)
		}

		return held
	}
	for _, relation := range loaded {
		if related, ok := scoped[relation.Name]; ok {
			if err := keepRelated(fields(relation), func(items []any) ([]bool, error) { return related.among(ctx, related.scoped(ctx), items) }); err != nil {
				return err
			}
		}
	}
	// The resource's own query may have loaded them.
	for _, relation := range denied {
		for _, field := range fields(relation) {
			field.SetZero()
		}
	}

	return nil
}

// keepRelated leaves in fields, each a relationship of one record, the related records that keeps tells to keep.
func keepRelated(fields []reflect.Value, keeps func(items []any) ([]bool, error)) error {
	itemsOf := func(field reflect.Value) []reflect.Value {
		var items []reflect.Value
		switch {
		case field.Kind() == reflect.Slice:
			for i := range field.Len() {
				items = append(items, field.Index(i))
			}
		case !field.IsZero():
			items = []reflect.Value{field}
		}

		return items
	}
	var records []any
	for _, field := range fields {
		for _, item := range itemsOf(field) {
			records = append(records, item.Interface())
		}
	}
	if len(records) == 0 {
		return nil
	}
	kept, err := keeps(records)
	if err != nil {
		return err
	}
	for _, field := range fields {
		items := itemsOf(field)
		own := kept[:len(items)]
		kept = kept[len(items):]
		if field.Kind() != reflect.Slice {
			if len(own) > 0 && !own[0] {
				field.SetZero()
			}
			continue
		}
		if len(items) == 0 {
			continue
		}
		left := reflect.MakeSlice(field.Type(), 0, len(items))
		for i, item := range items {
			if own[i] {
				left = reflect.Append(left, item)
			}
		}
		field.Set(left)
	}

	return nil
}

// How many keys a query names, below what each engine takes.
const maxKeys = 10_000

// among tells which of records query holds.
func (r *resource) among(ctx context.Context, query rows.Rows, records []any) ([]bool, error) {
	names := make([]string, len(records))
	var keys []any
	in := make(map[string]bool, len(records))
	for i, record := range records {
		key, err := model.RouteKey(record, r.resolved.keyColumn)
		if err != nil {
			return nil, err
		}
		names[i] = fmt.Sprint(key)
		if _, ok := in[names[i]]; !ok {
			in[names[i]] = false
			keys = append(keys, key)
		}
	}
	for some := range slices.Chunk(keys, maxKeys) {
		found, err := query.WhereIn(r.resolved.keyColumn, some).Get(ctx)
		if err != nil {
			return nil, err
		}
		for _, record := range found {
			key, err := model.RouteKey(record, r.resolved.keyColumn)
			if err != nil {
				return nil, err
			}
			in[fmt.Sprint(key)] = true
		}
	}
	held := make([]bool, len(names))
	for i, name := range names {
		held[i] = in[name]
	}

	return held, nil
}

func hiddenEntries(ctx context.Context, all []bind.Entry, record any) (map[string]bool, error) {
	hidden := map[string]bool{}
	for _, entry := range all {
		if entry.VisibleOn != nil && !entry.VisibleOn(record) {
			hidden[entry.Name] = true
			continue
		}
		if entry.VisibleFor == nil {
			continue
		}
		visible, err := entry.VisibleFor.Allows(ctx)
		if err != nil {
			return nil, err
		}
		if !visible {
			hidden[entry.Name] = true
		}
	}

	return hidden, nil
}

func (pg *resourcePages) viewEntries(r *web.Request, record any, page *pages.ResourcesView) error {
	shown, err := pg.resource.recordEntries(r, record, schema.OperationView, func(_ context.Context, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error) {
		return pg.shownRecordAction(r, what, named, url, record)
	})
	if err != nil {
		return err
	}
	page.EntryURLs = shown.urls
	if shown.infolist == nil {
		pg.resource.showEntries(page.Record, shown.values)
		return nil
	}
	page.Resource = schemaProp(r, &pg.panel.broadcasting, pg.resource, func() (schemaChanges, error) {
		return schemaChanges{Crumbs: pg.crumbs(r), Infolist: shown.infolist}, nil
	})
	kept := project(page.Record, append(pg.resource.namingColumns(), schema.RecordTitle))
	pg.resource.showEntries(kept, shown.values)
	page.Record, page.EntryIcons = kept, shown.icons
	// Only the form reads its selects' labels and its file fields' URLs.
	page.OptionLabels, page.FileURLs, page.DownloadURLs, page.FileDetails = nil, nil, nil, nil
	for _, section := range shown.lazy {
		if page.LazyEntries == nil {
			page.LazyEntries = inertia.Props{}
		}
		page.LazyEntries[section] = inertia.Optional(func(ctx context.Context) (schema.EntryStates, error) {
			return pg.resource.lazyEntries(ctx, record, section)
		})
	}

	return nil
}

func (pg *resourcePages) recordView(r *web.Request) *web.Response {
	trace := newTrace(pg.resource, "view")
	record, err := trace.query(r, func(r *web.Request) (any, error) { return pg.resource.find(r, r.PathValue("record")) })
	if err != nil {
		return web.Fail(err)
	}
	pg = pg.reading()
	if err := trace.authorize(r, func(r *web.Request) error { return pg.authorizeViewPage(r, record) }); err != nil {
		return web.Fail(err)
	}
	view, err := pg.recordViewOf(r, record, pg.resource.filesFor(r, record, nil))
	if err != nil {
		return web.Fail(err)
	}

	view.Resource.IconNodes = icons.Merge(view.Resource.IconNodes, icons.Of(view.Resource))

	return web.JSON(view).WithHeader("Cache-Control", "no-store")
}

func (pg *resourcePages) recordViewOf(r *web.Request, record any, viewer upload.Viewer) (schema.RecordView, error) {
	attributes, err := pg.resource.attributes(r, pageReader, record)
	if err != nil {
		return schema.RecordView{}, err
	}
	view := schema.RecordView{Record: attributes, EntryURLs: map[string]string{}}
	shown, err := pg.resource.recordEntries(r, record, schema.OperationView, func(_ context.Context, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error) {
		return pg.shownRecordAction(r, what, named, url, record)
	})
	if err != nil {
		return view, err
	}
	view.EntryURLs = shown.urls
	if shown.infolist != nil {
		return pg.infolistView(r, record, shown, view)
	}
	pg.resource.showEntries(view.Record, shown.values)
	if pg.panel.accounts.IsGuestRead(r) {
		if view.Resource, err = pg.resource.declaredFor(r); err != nil {
			return view, err
		}
		var form formAnswer
		if form, err = answerForm(r, pg.resource); err != nil {
			return view, err
		}
		if view.Resource.Form, err = form.form(pg.resource.declaration().schema.Form); err != nil {
			return view, err
		}
	} else {
		if view.Resource, err = pg.resource.declaredFor(r); err != nil {
			return view, err
		}
		view.Resource.Breadcrumbs = slices.Concat(pg.crumbs(r), view.Resource.Breadcrumbs)
	}
	if view.OptionLabels, err = pg.resource.optionLabels(r, schema.OperationView, record); err != nil {
		return view, err
	}
	if view.FileURLs, err = upload.FileURLs(r, pg.resource.formInputs(), attributes, viewer); err != nil {
		return view, err
	}
	if view.DownloadURLs, err = upload.DownloadURLs(r, pg.resource.formInputs(), attributes, viewer); err != nil {
		return view, err
	}
	view.FileDetails, err = upload.FileDetails(r, pg.resource.formInputs(), attributes, viewer)

	return view, err
}

func (pg *resourcePages) infolistView(r *web.Request, record any, shown recordEntries, view schema.RecordView) (schema.RecordView, error) {
	declared, err := pg.resource.declaredFor(r)
	if err != nil {
		return view, err
	}
	declared.Infolist, declared.IconNodes = shown.infolist, shown.icons
	declared.Breadcrumbs = slices.Concat(pg.crumbs(r), declared.Breadcrumbs)
	kept := project(view.Record, append(pg.resource.namingColumns(), schema.RecordTitle))
	pg.resource.showEntries(kept, shown.values)
	view.Resource, view.Record = declared, kept
	for _, section := range shown.lazy {
		states, err := pg.resource.lazyEntries(r, record, section)
		if err != nil {
			return view, err
		}
		if view.LazyEntries == nil {
			view.LazyEntries = map[string]schema.EntryStates{}
		}
		view.LazyEntries[section] = states
	}

	return view, nil
}

func (pg *resourcePages) formEntries(r *web.Request, record any, operation schema.Operation, attributes schema.ResourceRecord, urls map[string]string) error {
	shown, err := pg.resource.formStates(pg.forViewer(r, record), record, operation)
	if err != nil {
		return err
	}
	pg.resource.showEntries(attributes, shown.Values)
	maps.Copy(urls, shown.URLs)

	return nil
}

func (pg *resourcePages) shownRecordAction(r *web.Request, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error) {
	var items []bind.ActionItem
	if url != nil {
		items = []bind.ActionItem{{Action: url}}
	} else {
		for _, place := range []actionPlace{placeRecord, placeViewHeader} {
			if action, ok := findActionOf(pg.placed(place), named); ok {
				items = []bind.ActionItem{{Action: action}}
				break
			}
		}
	}
	if len(items) == 0 {
		return nil, fmt.Errorf("halogen: %s's action %s isn't one of the resource's record actions", what, named)
	}
	state, err := pg.actionState(r, items[0].Action, record)
	if state == nil || err != nil {
		return nil, err
	}
	shown, err := actionSchema(r, items)
	if err != nil || len(shown) == 0 || shown[0].Action == nil {
		return nil, err
	}

	return &schema.EntryAction{Action: *shown[0].Action, State: state}, nil
}
