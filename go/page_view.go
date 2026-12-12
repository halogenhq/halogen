package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"

	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// InfolistSchema is a resource's infolist, which entries.New builds.
type InfolistSchema interface {
	BindInfolist(probe *bind.Probe) (bind.Infolist, error)
}

// Infolist sets what the resource's View page shows of a record, which
// build declares over the model's probe, in place of its form read-only:
//
//	resource.Infolist(func(p *models.Post) *entries.Infolist {
//		return entries.New(entries.NewTextEntry(&p.Title), form.NewSection("Activity").Lazy().Schema(…))
//	})
func (r *Resource[M, U]) Infolist[I InfolistSchema](build func(p *M) I) *Resource[M, U] {
	r.infolist = func(probe *bind.Probe, p *M) (bind.Infolist, error) { return build(p).BindInfolist(probe) }

	return r
}

// resourceEntries is what a resource shows of a record beside its form's
// fields: its infolist and its form's entries, as they bind.
type resourceEntries struct {
	infolist *bind.Infolist
	form     []bind.Entry
}

// bootEntries binds the resource's infolist over its model's probe, beside
// form, the form's entries, and refuses a suffix action that none of the
// record's actions is.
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
	for _, entry := range infolist.Entries {
		if entry.SuffixAction == "" {
			continue
		}
		_, inRecord := findAction(r.actions.bound[placeRecord], entry.SuffixAction)
		_, inHeader := findAction(r.actions.bound[placeViewHeader], entry.SuffixAction)
		if !inRecord && !inHeader {
			problems = append(problems, fmt.Errorf("its infolist's %s entry shows the %s action, which isn't one of its record actions: add it to RecordActions or ViewHeaderActions", entry.Name, entry.SuffixAction))
		}
	}
	r.entries.infolist = &infolist
	r.declared.Infolist = &infolist.Schema

	return problems
}

// recordEntries is what a record's page shows of its entries: their states
// and URLs, and on a View page that shows an infolist, the infolist as the
// user sees it on the record and the keys of its lazy sections.
type recordEntries struct {
	values   map[string]jsontext.Value
	urls     map[string]string
	infolist *schema.Infolist
	lazy     []string
}

// entryReads is a resource that shows its records' entries.
type entryReads interface {
	hasInfolist() bool
	recordEntries(ctx context.Context, record any, operation schema.Operation, suffix suffixActions) (recordEntries, error)
	lazyEntries(ctx context.Context, record any, section string) (schema.EntryStates, error)
}

// suffixActions returns the action that entry shows after its value on
// record, or nil.
type suffixActions func(ctx context.Context, entry bind.Entry, record any) (*schema.EntryAction, error)

func (r *Resource[M, U]) hasInfolist() bool {
	return r.entries.infolist != nil
}

// recordEntries returns the entries of record's page of operation: the
// infolist's, outside its lazy sections, on a View page that shows one, or
// else the form's, with what the user on ctx may see of them.
func (r *Resource[M, U]) recordEntries(ctx context.Context, record any, operation schema.Operation, suffix suffixActions) (recordEntries, error) {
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
	adjusted, err := bind.Adjust(ctx, infolist.Adjustments, schema.Form{Columns: infolist.Schema.Columns, Components: infolist.Schema.Components})
	if err != nil {
		return shown, err
	}
	actions := map[string]schema.EntryAction{}
	for _, entry := range all {
		if hidden[entry.Name] || entry.SuffixAction == "" && entry.SuffixURLAction == nil {
			continue
		}
		action, err := suffix(ctx, entry, record)
		if err != nil {
			return shown, err
		}
		if action != nil {
			actions[entry.Name] = *action
		}
	}
	components, err := shownComponents(adjusted.Components, hidden, actions)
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

// lazyEntries returns the states of the entries of the infolist's lazy
// section whose key is section, on record, as the user on ctx may see them.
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

// statesOf returns the states of the entries among all that the lazy
// section section holds, or that no lazy section holds when it is "", on
// record's page of operation, but the hidden ones. It loads the
// relationships that they read first.
func (r *Resource[M, U]) statesOf(ctx context.Context, record any, all []bind.Entry, hidden map[string]bool, operation schema.Operation, section string) (schema.EntryStates, error) {
	states := schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}
	var shown []bind.Entry
	var relations []string
	for _, entry := range all {
		if entry.Lazy != section || hidden[entry.Name] || entry.IsHiddenOn(operation) {
			continue
		}
		shown = append(shown, entry)
		for _, relation := range entry.Relations {
			if !slices.Contains(relations, relation) {
				relations = append(relations, relation)
			}
		}
	}
	if len(shown) == 0 {
		return states, nil
	}
	stored := record.(*M)
	if len(relations) > 0 {
		if err := model.Load(ctx, stored, relations...); err != nil {
			return states, err
		}
	}
	attributes, err := wireRecord(stored)
	if err != nil {
		return states, err
	}
	for _, entry := range shown {
		value, err := entry.State(ctx, stored, attributes)
		if err != nil {
			return states, err
		}
		encoded, err := json.Marshal(value)
		if err != nil {
			return states, fmt.Errorf("halogen: the %s entry's state: %w", entry.Name, err)
		}
		states.Values[entry.Name] = encoded
		if entry.URL != nil {
			if location := entry.URL(stored); location != "" {
				states.URLs[entry.Name] = location
			}
		}
	}

	return states, nil
}

// hiddenEntries returns the names of the entries among all that the user on
// ctx may not see, or that record doesn't show.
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

// shownComponents returns components without the hidden entries and the
// layouts that they leave empty, with each entry's suffix action of
// actions.
func shownComponents(components []schema.Component, hidden map[string]bool, actions map[string]schema.EntryAction) ([]schema.Component, error) {
	shown := make([]schema.Component, 0, len(components))
	for _, component := range components {
		if value, ok := component.Props["name"]; ok {
			var name string
			if err := json.Unmarshal(value, &name); err != nil {
				return nil, err
			}
			if hidden[name] {
				continue
			}
			if action, ok := actions[name]; ok {
				encoded, err := json.Marshal(action)
				if err != nil {
					return nil, err
				}
				component.Props = maps.Clone(component.Props)
				component.Props["suffixAction"] = encoded
			}
			shown = append(shown, component)
			continue
		}
		value, ok := component.Props["children"]
		if !ok {
			shown = append(shown, component)
			continue
		}
		var children []schema.Component
		if err := json.Unmarshal(value, &children); err != nil {
			return nil, err
		}
		kept, err := shownComponents(children, hidden, actions)
		if err != nil {
			return nil, err
		}
		if len(children) > 0 && len(kept) == 0 {
			continue
		}
		encoded, err := json.Marshal(kept)
		if err != nil {
			return nil, err
		}
		component.Props = maps.Clone(component.Props)
		component.Props["children"] = encoded
		shown = append(shown, component)
	}

	return shown, nil
}

// viewEntries gives props, a record's View page, its entries. With an
// infolist, the record holds its route key, its title attribute and the
// states of the entries outside lazy sections, the resource prop the
// infolist as the user sees it on the record, and lazy each lazy section's
// states as the optional prop lazyEntries.<key>. Without one, the record
// holds its form's fields and the states of the form's entries.
func (pg *resourcePages[U]) viewEntries(r *web.Request, record any, props *schema.ResourcesViewProps, lazy inertia.Props) error {
	reads, ok := pg.resource.(entryReads)
	if !ok {
		return nil
	}
	shown, err := reads.recordEntries(r, record, schema.OperationView, func(ctx context.Context, entry bind.Entry, record any) (*schema.EntryAction, error) {
		return pg.suffixAction(r, entry, record)
	})
	if err != nil {
		return err
	}
	props.EntryURLs = shown.urls
	if shown.infolist == nil {
		maps.Copy(props.Record, shown.values)
		return nil
	}
	declared, err := pg.resource.Declared(r)
	if err != nil {
		return err
	}
	declared.Infolist = shown.infolist
	resourceProp, err := onceSchema(declared)
	if err != nil {
		return err
	}
	lazy["resource"] = resourceProp
	kept := schema.ResourceRecord{}
	for _, column := range []string{declared.RecordRouteKeyName, deref(declared.RecordTitleAttribute)} {
		if value, ok := props.Record[column]; ok && column != "" {
			kept[column] = value
		}
	}
	maps.Copy(kept, shown.values)
	props.Record = kept
	props.OptionLabels = schema.Nullable[schema.OptionLabels]{}
	// Only the form reads its file fields' URLs.
	delete(lazy, "fileUrls")
	for _, section := range shown.lazy {
		lazy["lazyEntries."+section] = inertia.Optional(func(ctx context.Context) (schema.EntryStates, error) {
			return reads.lazyEntries(ctx, record, section)
		})
	}

	return nil
}

// formEntries adds the states of the form's entries on record's page of
// operation to attributes, the record that the page receives, and their URLs
// to urls.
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

// suffixAction returns the action that entry shows after its value on
// record, as the user may see it, or nil when the record shows none.
func (pg *resourcePages[U]) suffixAction(r *web.Request, entry bind.Entry, record any) (*schema.EntryAction, error) {
	var items []bind.ActionItem
	if entry.SuffixURLAction != nil {
		items = []bind.ActionItem{{Action: entry.SuffixURLAction}}
	} else {
		for _, place := range []actionPlace{placeRecord, placeViewHeader} {
			if action, ok := findAction(pg.placed(place), entry.SuffixAction); ok {
				items = []bind.ActionItem{{Action: action}}
				break
			}
		}
	}
	if len(items) == 0 {
		return nil, fmt.Errorf("halogen: the %s entry's suffix action %s isn't one of the resource's record actions", entry.Name, entry.SuffixAction)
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

// deref returns the value that value points at, or its zero value.
func deref[T any](value *T) T {
	if value == nil {
		var zero T
		return zero
	}

	return *value
}
