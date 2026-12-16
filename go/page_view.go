package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"

	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// Infolist sets what the resource's View page shows of a record, which
// build declares over the model's probe, in place of its form read-only:
//
//	resource.Infolist(func(p *models.Post) *entries.Infolist {
//		return entries.New(entries.NewTextEntry(&p.Title), form.NewSection("Activity").Lazy().Schema(…))
//	})
func (r *Resource[M, U]) Infolist(build func(p *M) *entries.Infolist) *Resource[M, U] {
	r.infolist = func(probe *bind.Probe, p *M) (bind.Infolist, error) { return build(p).BindInfolist(probe) }

	return r
}

type resourceEntries struct {
	infolist *bind.Infolist
	form     []bind.Entry
}

func (r *Resource[M, U]) bootEntries(probe *bind.Probe, p *M, form []bind.Entry) []error {
	r.entries.form = form
	if r.infolist == nil {
		return nil
	}
	infolist, err := r.infolist(probe, p)
	if err != nil {
		return []error{fmt.Errorf("its infolist: %w", err)}
	}
	var problems []error
	offered := func(named reflect.Type) bool {
		_, inRecord := findActionOf(r.actions.bound[placeRecord], named)
		_, inHeader := findActionOf(r.actions.bound[placeViewHeader], named)
		return inRecord || inHeader
	}
	for _, entry := range infolist.Entries {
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
	r.entries.infolist = &infolist
	r.declared.Infolist = &infolist.Schema

	return problems
}

type recordEntries struct {
	values   map[string]jsontext.Value
	urls     map[string]string
	infolist *schema.Infolist
	lazy     []string
}

type entryReads interface {
	hasInfolist() bool
	recordEntries(ctx context.Context, record any, operation schema.Operation, suffix recordActions) (recordEntries, error)
	lazyEntries(ctx context.Context, record any, section string) (schema.EntryStates, error)
}

type recordActions func(ctx context.Context, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error)

func (r *Resource[M, U]) hasInfolist() bool {
	return r.entries.infolist != nil
}

func (r *Resource[M, U]) recordEntries(ctx context.Context, record any, operation schema.Operation, suffix recordActions) (recordEntries, error) {
	shown := recordEntries{values: map[string]jsontext.Value{}, urls: map[string]string{}}
	all := r.entries.form
	if operation == schema.OperationView && r.entries.infolist != nil {
		all = r.entries.infolist.Entries
	}
	hidden, err := hiddenEntries(ctx, all, record)
	if err != nil {
		return shown, err
	}
	states, err := r.statesOf(ctx, record, all, hidden, operation, "")
	if err != nil {
		return shown, err
	}
	shown.values, shown.urls = states.Values, states.URLs
	if operation != schema.OperationView || r.entries.infolist == nil {
		return shown, nil
	}
	infolist := r.entries.infolist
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
			resolved = append(resolved, bind.Adjustment{Path: adjustment.Path, VisibleFor: func(context.Context) (bool, error) { return false, nil }})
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

func (r *Resource[M, U]) lazyEntries(ctx context.Context, record any, section string) (schema.EntryStates, error) {
	if r.entries.infolist == nil {
		return schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}, nil
	}
	all := r.entries.infolist.Entries
	hidden, err := hiddenEntries(ctx, all, record)
	if err != nil {
		return schema.EntryStates{}, err
	}

	return r.statesOf(ctx, record, all, hidden, schema.OperationView, section)
}

// The relationships and the aggregates that the entries show are loaded first.
func (r *Resource[M, U]) statesOf(ctx context.Context, record any, all []bind.Entry, hidden map[string]bool, operation schema.Operation, section string) (schema.EntryStates, error) {
	states := schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}
	var shown []bind.Entry
	var relations []bind.Relation
	var aggregates []bind.Aggregate
	for _, entry := range all {
		if entry.Lazy != section || hidden[entry.Name] || entry.IsHiddenOn(operation) {
			continue
		}
		shown = append(shown, entry)
		if entry.Aggregate != nil {
			aggregates = append(aggregates, *entry.Aggregate)
		}
		for _, relation := range entry.Relations {
			if !slices.ContainsFunc(relations, func(loaded bind.Relation) bool { return loaded.Name == relation.Name }) {
				relations = append(relations, relation)
			}
		}
	}
	if len(shown) == 0 {
		return states, nil
	}
	stored := record.(*M)
	if err := loadRelations(ctx, stored, relations); err != nil {
		return states, err
	}
	if err := r.entryAggregates(ctx, stored, aggregates); err != nil {
		return states, err
	}

	return entryStates(ctx, stored, shown)
}

func entryStates(ctx context.Context, record any, shown []bind.Entry) (schema.EntryStates, error) {
	states := schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}
	attributes, err := wireRecord(record)
	if err != nil {
		return states, err
	}
	for _, entry := range shown {
		value, err := entry.State(ctx, record, attributes)
		if err != nil {
			return states, err
		}
		encoded, err := json.Marshal(value)
		if err != nil {
			return states, fmt.Errorf("halogen: the %s entry's state: %w", entry.Name, err)
		}
		states.Values[entry.Name] = encoded
		if entry.URL != nil {
			if location := entry.URL(record); location != "" {
				states.URLs[entry.Name] = location
			}
		}
	}

	return states, nil
}

func modalContent(ctx context.Context, content *bind.Infolist, record any) (*schema.EntryStates, error) {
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
	states, err := entryStates(ctx, record, shown)

	return &states, err
}

// Loaded records keep to their resource's scope and policy; a model without a resource in the panel loads whole.
func loadRelations[M any](ctx context.Context, stored *M, relations []bind.Relation) error {
	panel, _ := ctx.Value(panelKey{}).(requestPanel)
	var loaded, denied []bind.Relation
	scoped := map[string]scopedResource{}
	for _, relation := range relations {
		if panel != nil {
			if related, ok := panel.resourceOf(modelOf(relation.Related)); ok {
				allowed, err := isAllowed(related.authorizeViewAny(ctx))
				if err != nil {
					return err
				}
				if !allowed {
					denied = append(denied, relation)
					continue
				}
				scoped[relation.Name] = related
			}
		}
		loaded = append(loaded, relation)
	}
	if len(loaded) > 0 {
		names := make([]string, len(loaded))
		for i, relation := range loaded {
			names[i] = relation.Name
		}
		if err := model.LoadMissing(ctx, stored, names...); err != nil {
			return err
		}
	}
	record := reflect.ValueOf(stored).Elem()
	for _, relation := range loaded {
		if related, ok := scoped[relation.Name]; ok {
			if err := keepReached(ctx, related, record.FieldByIndex(relation.Index)); err != nil {
				return err
			}
		}
	}
	// The resource's own query may have loaded them.
	for _, relation := range denied {
		record.FieldByIndex(relation.Index).SetZero()
	}

	return nil
}

// A join row's element embeds the model.
func modelOf(element reflect.Type) reflect.Type {
	for i := range element.NumField() {
		if element.Field(i).Tag.Get("model") != "join" {
			continue
		}
		for j := range element.NumField() {
			if element.Field(j).Anonymous {
				return element.Field(j).Type
			}
		}
	}

	return element
}

func keepReached(ctx context.Context, related scopedResource, field reflect.Value) error {
	var items []reflect.Value
	switch {
	case field.Kind() == reflect.Slice:
		for i := range field.Len() {
			items = append(items, field.Index(i))
		}
	case !field.IsZero():
		items = []reflect.Value{field}
	}
	if len(items) == 0 {
		return nil
	}
	records := make([]any, len(items))
	for i, item := range items {
		records[i] = item.Interface()
	}
	reached, err := related.reached(ctx, records)
	if err != nil {
		return err
	}
	if field.Kind() != reflect.Slice {
		if !reached[0] {
			field.SetZero()
		}
		return nil
	}
	kept := reflect.MakeSlice(field.Type(), 0, len(items))
	for i, item := range items {
		if reached[i] {
			kept = reflect.Append(kept, item)
		}
	}
	field.Set(kept)

	return nil
}

func (r *Resource[M, U]) reached(ctx context.Context, records []any) ([]bool, error) {
	keys := make([]any, len(records))
	for i, record := range records {
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return nil, err
		}
		keys[i] = key
	}
	found, err := r.scoped(ctx).WhereIn(r.keyColumn, keys).Get(ctx)
	if err != nil {
		return nil, err
	}
	in := make(map[string]bool, len(found))
	for i := range found {
		key, err := model.RouteKey(&found[i], r.keyColumn)
		if err != nil {
			return nil, err
		}
		in[fmt.Sprint(key)] = true
	}
	reached := make([]bool, len(keys))
	for i, key := range keys {
		reached[i] = in[fmt.Sprint(key)]
	}

	return reached, nil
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
		visible, err := entry.VisibleFor(ctx)
		if err != nil {
			return nil, err
		}
		if !visible {
			hidden[entry.Name] = true
		}
	}

	return hidden, nil
}

func (pg *resourcePages[U]) viewEntries(r *web.Request, record any, page *pages.ResourcesView) error {
	reads, ok := pg.resource.(entryReads)
	if !ok {
		return nil
	}
	shown, err := reads.recordEntries(r, record, schema.OperationView, func(_ context.Context, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error) {
		return pg.shownRecordAction(r, what, named, url, record)
	})
	if err != nil {
		return err
	}
	page.EntryURLs = shown.urls
	if shown.infolist == nil {
		maps.Copy(page.Record, shown.values)
		return nil
	}
	declared, err := pg.resource.declaredFor(r)
	if err != nil {
		return err
	}
	declared.Infolist = shown.infolist
	if page.Resource, err = pg.panel.onceSchema(declared); err != nil {
		return err
	}
	kept := schema.ResourceRecord{}
	for _, column := range []string{declared.RecordRouteKeyName, optional.Value(declared.RecordTitleAttribute)} {
		if value, ok := page.Record[column]; ok && column != "" {
			kept[column] = value
		}
	}
	maps.Copy(kept, shown.values)
	page.Record = kept
	// Only the form reads its selects' labels and its file fields' URLs.
	page.OptionLabels, page.FileURLs, page.DownloadURLs = nil, nil, nil
	for _, section := range shown.lazy {
		if page.LazyEntries == nil {
			page.LazyEntries = inertia.Props{}
		}
		page.LazyEntries[section] = inertia.Optional(func(ctx context.Context) (schema.EntryStates, error) {
			return reads.lazyEntries(ctx, record, section)
		})
	}

	return nil
}

func (pg *resourcePages[U]) recordView(r *web.Request) *web.Response {
	trace := newTrace(pg.resource, "view")
	record, err := trace.query(r, func(r *web.Request) (any, error) { return pg.resource.find(r, r.PathValue("record")) })
	if err != nil {
		return web.Fail(err)
	}
	if err := trace.authorize(r, func(r *web.Request) error { return pg.resource.authorize(r, schema.RecordAbilityView, record) }); err != nil {
		return web.Fail(err)
	}
	view, err := pg.recordViewOf(r, record)
	if err != nil {
		return web.Fail(err)
	}

	view.Resource.IconNodes = icons.Of(view.Resource)

	return web.JSON(view).WithHeader("Cache-Control", "no-store")
}

func (pg *resourcePages[U]) recordViewOf(r *web.Request, record any) (schema.RecordView, error) {
	attributes, err := pg.resource.attributes(r, record)
	if err != nil {
		return schema.RecordView{}, err
	}
	view := schema.RecordView{Record: attributes, EntryURLs: map[string]string{}}
	if reads, ok := pg.resource.(entryReads); ok {
		shown, err := reads.recordEntries(r, record, schema.OperationView, func(_ context.Context, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error) {
			return pg.shownRecordAction(r, what, named, url, record)
		})
		if err != nil {
			return view, err
		}
		view.EntryURLs = shown.urls
		if shown.infolist != nil {
			return pg.infolistView(r, record, reads, shown, view)
		}
		maps.Copy(view.Record, shown.values)
	}
	if pg.panel.accounts.IsGuestRead(r) {
		if view.Resource, err = pg.resource.declaredFor(r); err != nil {
			return view, err
		}
		if view.Resource.Form, err = pg.resource.guestForm(r); err != nil {
			return view, err
		}
		view.OptionLabels, err = pg.resource.guestOptionLabels(r, record, func(model reflect.Type) (bool, error) {
			related, ok := pg.panel.resourceOf(model)
			if !ok {
				return false, nil
			}
			return isAllowed(related.authorizeViewAny(r))
		})
	} else {
		if view.Resource, err = pg.declared(r); err != nil {
			return view, err
		}
		view.OptionLabels, err = pg.optionLabels(r, record)
	}
	if err != nil {
		return view, err
	}
	if view.FileURLs, err = upload.FileURLs(r, pg.resource.formInputs(), attributes, true); err != nil {
		return view, err
	}
	view.DownloadURLs, err = upload.DownloadURLs(r, pg.resource.formInputs(), attributes, true)

	return view, err
}

func (pg *resourcePages[U]) infolistView(r *web.Request, record any, reads entryReads, shown recordEntries, view schema.RecordView) (schema.RecordView, error) {
	declared, err := pg.resource.declaredFor(r)
	if err != nil {
		return view, err
	}
	declared.Infolist = shown.infolist
	kept := schema.ResourceRecord{}
	for _, column := range []string{declared.RecordRouteKeyName, optional.Value(declared.RecordTitleAttribute)} {
		if value, ok := view.Record[column]; ok && column != "" {
			kept[column] = value
		}
	}
	maps.Copy(kept, shown.values)
	view.Resource, view.Record = declared, kept
	for _, section := range shown.lazy {
		states, err := reads.lazyEntries(r, record, section)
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

func (pg *resourcePages[U]) formEntries(r *web.Request, record any, operation schema.Operation, attributes schema.ResourceRecord, urls map[string]string) error {
	reads, ok := pg.resource.(entryReads)
	if !ok {
		return nil
	}
	shown, err := reads.recordEntries(r, record, operation, nil)
	if err != nil {
		return err
	}
	maps.Copy(attributes, shown.values)
	maps.Copy(urls, shown.urls)

	return nil
}

func (pg *resourcePages[U]) shownRecordAction(r *web.Request, what string, named reflect.Type, url *bind.Action, record any) (*schema.EntryAction, error) {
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
	if err != nil {
		return nil, err
	}
	// A URL action that the record gives no URL shows nowhere.
	if state == nil && items[0].Action.Kind == bind.ActionURL {
		return nil, nil
	}
	shown, err := actionSchema(r, items)
	if err != nil || len(shown) == 0 || shown[0].Action == nil {
		return nil, err
	}

	return &schema.EntryAction{Action: *shown[0].Action, State: state}, nil
}
