package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/url"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

const chosenEntries = "entries[]"

func peekURLOf(peek bind.RelatedPeek) recordURL {
	return func(r *resource, ctx context.Context, record any) (string, error) {
		if r.resolved.entries.infolist == nil {
			return "", nil
		}
		if ok, err := isAllowed(r.authorizeViewPage(ctx, record)); !ok {
			return "", err
		}
		key, err := r.routeKeyOf(record)
		if err != nil {
			return "", err
		}
		location, err := pageURL(ctx, r, "peek", key)
		if err != nil || peek.Entries == nil {
			return location, err
		}

		return location + "?" + url.Values{chosenEntries: peek.Entries}.Encode(), nil
	}
}

// The columns of the list and the entries of the infolist that peek at their related record.
func (r *resource) peeks() []bind.RelatedPeek {
	peeks := slices.Clone(r.resolved.list.RelatedPeeks)
	if infolist := r.resolved.entries.infolist; infolist != nil {
		for _, entry := range infolist.Entries {
			if entry.Peek != nil {
				peeks = append(peeks, *entry.Peek)
			}
		}
	}

	return peeks
}

func (p *panel) peekProblems(owner string, peeks []bind.RelatedPeek) []error {
	var problems []error
	for _, peek := range peeks {
		related, ok := p.linkedResourceOf(peek.Model)
		if !ok || related.resolved.entries.infolist == nil || related.pages.withoutView {
			problems = append(problems, fmt.Errorf("halogen: %s can't peek at the related record of %s: the panel has no resource of %s with an infolist, or only one nested under a parent record. Add an Infolist to the model's resource, whose entries the peek shows, or drop Peek. `%s` writes the resource, once Peek is out", owner, peek.Name, peek.Model, p.resourceCommand(peek.Model)))
			continue
		}
		for _, name := range peek.Entries {
			if !slices.ContainsFunc(related.resolved.entries.infolist.Entries, func(entry bind.Entry) bool { return entry.Name == name }) {
				problems = append(problems, fmt.Errorf("halogen: %s can't peek at the related record of %s: the infolist of the %s resource has no entry of %s: add it there, or choose another", owner, peek.Name, related.Labels().Slug, name))
			}
		}
	}

	return problems
}

// The View page's infolist as the user sees it on the record, narrowed to what the card shows.
func (pg *resourcePages) peek(r *web.Request) *web.Response {
	infolist := pg.resource.resolved.entries.infolist
	if infolist == nil {
		return web.Abort(404)
	}
	trace := newTrace(pg.resource, "view")
	record, err := trace.query(r, func(r *web.Request) (any, error) { return pg.resource.find(r, r.PathValue("record")) })
	if err != nil {
		return web.Fail(err)
	}
	pg = pg.reading()
	if err := trace.authorize(r, func(r *web.Request) error { return pg.authorizeViewPage(r, record) }); err != nil {
		return web.Fail(err)
	}
	peek, err := pg.resource.peekAt(r, record, r.URL.Query()[chosenEntries])
	if err != nil {
		return web.Fail(err)
	}
	peek.IconNodes = icons.Of(peek.Infolist)

	return web.JSON(peek).WithHeader("Cache-Control", "no-store")
}

func (r *resource) peekAt(ctx context.Context, record any, chosen []string) (schema.RecordPeek, error) {
	peek := schema.RecordPeek{States: schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}}
	noActions := func(context.Context, string, reflect.Type, *bind.Action, any) (*schema.EntryAction, error) {
		return nil, nil
	}
	shown, err := r.recordEntries(ctx, record, schema.OperationView, noActions)
	if err != nil {
		return peek, err
	}
	all := r.resolved.entries.infolist.Entries
	lazy := map[string]bool{}
	for _, entry := range all {
		lazy[entry.Name] = entry.Lazy != ""
	}
	if len(chosen) == 0 {
		peek.Infolist.Columns = shown.infolist.Columns
		if peek.Infolist.Components, err = bind.ShownComponents(shown.infolist.Components, lazy, nil); err != nil {
			return peek, err
		}
		kept := func(name string) bool { return !lazy[name] }

		peek.States.IconNodes = shown.icons

		return peek, addPeekStates(&peek.States, shown.values, shown.urls, kept)
	}
	entries := map[string]schema.Component{}
	if err := collectEntries(shown.infolist.Components, entries); err != nil {
		return peek, err
	}
	names := map[string]bool{}
	peek.Infolist = schema.Infolist{Columns: grid.Columns(1), Components: []schema.Component{}}
	for _, name := range chosen {
		if component, ok := entries[name]; ok && !names[name] {
			names[name] = true
			peek.Infolist.Components = append(peek.Infolist.Components, component)
		}
	}
	kept := func(name string) bool { return names[name] }
	if err := addPeekStates(&peek.States, shown.values, shown.urls, kept); err != nil {
		return peek, err
	}
	for _, section := range shown.lazy {
		if !slices.ContainsFunc(all, func(entry bind.Entry) bool { return entry.Lazy == section && names[entry.Name] }) {
			continue
		}
		states, err := r.lazyEntries(ctx, record, section)
		if err != nil {
			return peek, err
		}
		if err := addPeekStates(&peek.States, states.Values, states.URLs, kept); err != nil {
			return peek, err
		}
	}
	peek.States.IconNodes = icons.OfRecord(r.resolved.entries.infolist.Icons, peek.States.Values)

	return peek, nil
}

func collectEntries(components []schema.Component, entries map[string]schema.Component) error {
	for _, component := range components {
		if value, ok := component.Props["name"]; ok {
			var name string
			if err := json.Unmarshal(value, &name); err != nil {
				return err
			}
			entries[name] = component
			continue
		}
		value, ok := component.Props["children"]
		if !ok {
			continue
		}
		var children []schema.Component
		if err := json.Unmarshal(value, &children); err != nil {
			return err
		}
		if err := collectEntries(children, entries); err != nil {
			return err
		}
	}

	return nil
}

func addPeekStates(states *schema.EntryStates, values map[string]jsontext.Value, urls map[string]string, kept func(name string) bool) error {
	for name, value := range values {
		switch {
		case name == schema.RecordLocales || name == schema.MaxValues || name == schema.Currencies || name == schema.EntryStatesKey:
			beside := map[string]jsontext.Value{}
			for _, source := range []jsontext.Value{states.Values[name], value} {
				if len(source) == 0 {
					continue
				}
				if err := json.Unmarshal(source, &beside); err != nil {
					return err
				}
			}
			maps.DeleteFunc(beside, func(entry string, _ jsontext.Value) bool { return !kept(entry) })
			if len(beside) == 0 {
				continue
			}
			encoded, err := json.Marshal(beside, json.Deterministic(true))
			if err != nil {
				return err
			}
			states.Values[name] = encoded
		case name != schema.Peeks && kept(name):
			states.Values[name] = value
		}
	}
	for name, location := range urls {
		if kept(name) {
			states.URLs[name] = location
		}
	}

	return nil
}

// writePeeks adds to values, what shown shows of record, the URL that answers the peek of each entry with one.
func writePeeks(ctx context.Context, values map[string]jsontext.Value, shown []bind.Entry, record any) error {
	panel, _ := ctx.Value(panelKey{}).(*panel)
	if panel == nil || accountflows.IsGuest(ctx) {
		return nil
	}
	peeks := map[string]string{}
	for _, entry := range shown {
		if entry.Peek == nil {
			continue
		}
		related, ok := panel.linkedResourceOf(entry.Peek.Model)
		one := entry.Peek.Related(record)
		if !ok || one == nil {
			continue
		}
		locations, err := related.urlsOf(ctx, []any{one}, peekURLOf(*entry.Peek))
		if err != nil {
			return err
		}
		for _, location := range locations {
			peeks[entry.Name] = location
		}
	}
	if len(peeks) == 0 {
		return nil
	}
	encoded, err := json.Marshal(peeks, json.Deterministic(true))
	if err != nil {
		return err
	}
	values[schema.Peeks] = encoded

	return nil
}
