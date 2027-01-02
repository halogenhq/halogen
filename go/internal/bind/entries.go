package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// Entry is an entry of a form or an infolist as the panel reads it for each
// record: whether it shows, its state and the URL it links to.
type Entry struct {
	// Name is the entry's key in the record.
	Name string
	// Label is the entry's label, and LabelKey reads it in each request's
	// language.
	Label    string
	LabelKey *i18n.Label
	// Type is the Go type of its state, or nil for one that a function
	// computes and for a relationship's records themselves.
	Type reflect.Type
	// HiddenOn is the pages that leave it out, its layouts' among them.
	HiddenOn []schema.Operation
	// Lazy is the key of the lazy section that holds it, or "" outside one.
	Lazy string
	// VisibleFor, when set, decides who sees it, by its own VisibleFor and
	// its layouts'.
	VisibleFor *Ability
	// VisibleOn, when set, reports whether it shows on record.
	VisibleOn func(record any) bool
	// Conditional is whether an expression over a form's values shows or
	// hides one of its layouts.
	Conditional bool
	// HTML is whether it shows its value as HTML, and File whether its value
	// is the paths of files.
	HTML, File bool
	// RendersHTML is whether the server renders its text as HTML, Markdown
	// too.
	RendersHTML bool
	// Files, when set, is the disk of those files, and FileNames the record's
	// column that keeps their names, or "".
	Files     *files.Storage
	FileNames string
	// Relations is the relationships whose records its state reads, which
	// the page loads with the record through their related models'
	// resources.
	Relations []Relation
	// RelatedColumn is the column that it shows of its one relation's records, or
	// "" when it shows none.
	RelatedColumn string
	// State returns its state on record, whose attributes, as the browser
	// receives them, are attributes.
	State func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error)
	// URL, when set, returns the URL that it links to on record, or "".
	URL func(ctx context.Context, record any) (string, error)
	// SuffixAction is the type of the resource's record action that follows
	// its value, if any.
	SuffixAction reflect.Type
	// SuffixURLAction is the URL action that follows its value, if any.
	SuffixURLAction *Action
	// Aggregate, when set, is the aggregate of related records that it
	// shows, which the page computes with the record.
	Aggregate *Aggregate
	// Trend, when set, is what a sparkline draws of related records, which
	// the page computes with the record in place of State.
	Trend *Trend
	// OpensFiles is whether the entry opens files over the page, which only
	// the View page's infolist has.
	OpensFiles bool
	// ListsDetails is whether the entry shows the name, the size and the type
	// of each of its files, and ChecksFiles whether it leaves out one that
	// its disk lacks.
	ListsDetails, ChecksFiles bool
	// Peek, when set, is the related record that its value opens a card of.
	Peek *RelatedPeek
	// Maximum, when set, is what fills a progress entry's bar on record.
	Maximum *Maximum
	// Currency, when set, gives the currency of the amount on record, or "".
	Currency func(record any) string
	// OnRecord, when set, gives the color, the icon and the tooltip of its
	// value on record.
	OnRecord func(ctx context.Context, record any) schema.EntryState
	// Items are the entries of each item of the list that it repeats, which
	// Repeated returns from record, whose attributes, as the browser receives
	// them, are attributes.
	Items    []Entry
	Repeated func(record any, attributes schema.ResourceRecord) ([]any, error)
	// Translatable is whether the entry shows a translatable column's value
	// in the request's content locale.
	Translatable bool
}

// ShowsTranslations reports whether an entry that isn't hidden shows a text in
// the request's content locale: a translatable one, or one of a related
// record's column that the panel's driver on ctx translates.
func (i *Infolist) ShowsTranslations(ctx context.Context, hidden map[string]bool) bool {
	return slices.ContainsFunc(i.Entries, func(entry Entry) bool {
		return !hidden[entry.Name] && (entry.Translatable || entry.RelatedColumn != "" && translatesColumn(ctx, entry.Relations[0].Related, entry.RelatedColumn))
	})
}

// TranslatableEntries returns the names of the translatable ones among
// entries.
func TranslatableEntries(entries []Entry) []string {
	var names []string
	for _, entry := range entries {
		if entry.Translatable {
			names = append(names, entry.Name)
		}
	}

	return names
}

// IsComputed reports whether a function computes the entry's state, whatever
// column has its name.
func (e Entry) IsComputed() bool {
	return e.Type == nil && len(e.Relations) == 0 && e.Aggregate == nil && e.Trend == nil
}

// IsHiddenOn reports whether the page of operation leaves the entry out.
func (e Entry) IsHiddenOn(operation schema.Operation) bool {
	for _, hidden := range e.HiddenOn {
		if hidden == operation {
			return true
		}
	}

	return false
}

// EntryPlace is where an entry binds: the pages that its layouts leave out,
// the users whom they show to, the records that they show on, the lazy
// section that holds it and whether it is an infolist's rather than a
// form's, whose layouts an expression over its values may hide.
type EntryPlace struct {
	HiddenOn    []schema.Operation
	VisibleFor  []*Ability
	VisibleOn   []func(record any) bool
	Conditional bool
	Lazy        string
	Infolist    bool
}

// Infolist is a bound infolist: its schema, its entries, and what its
// layouts change for each request.
type Infolist struct {
	Schema      schema.Infolist
	Entries     []Entry
	Adjustments []Adjustment
	// Icons are the icon entries whose values name their icons.
	Icons []icons.Entry
}

// ConditionProblem refuses the VisibleWhen and the HiddenWhen of an infolist
// that the browser gets before the record it shows.
func (i Infolist) ConditionProblem(what string) error {
	if slices.ContainsFunc(i.Adjustments, func(adjustment Adjustment) bool { return adjustment.ReadsRecord }) {
		return fmt.Errorf("%s has a component with VisibleWhen or HiddenWhen, which read the record of a View page: show it in the resource's Infolist", what)
	}

	return nil
}

// Sharing returns entries, those of one form or infolist, on the page of
// operation, or on any page without one, where an entry with Markdown or HTML gives its state to every
// entry of its name, the last of several: a record has one value of a name.
func Sharing(entries []Entry, operation schema.Operation) []Entry {
	rendered := map[string]Entry{}
	for _, entry := range entries {
		if entry.RendersHTML && !entry.IsHiddenOn(operation) {
			rendered[entry.Name] = entry
		}
	}
	if len(rendered) == 0 {
		return entries
	}
	shared := slices.Clone(entries)
	for i, entry := range shared {
		if from, ok := rendered[entry.Name]; ok {
			shared[i].State, shared[i].Trend, shared[i].Translatable = from.State, nil, from.Translatable
			shared[i].Relations, shared[i].RelatedColumn = from.Relations, from.RelatedColumn
		}
	}

	return shared
}

// KeepFields moves in values, the states of entries on operation's page, the
// HTML of the columns that a field of inputs shows there under
// schema.RecordHTML. The field keeps its own value, which an edit saves.
func KeepFields(values map[string]jsontext.Value, entries []Entry, inputs []Input, access Access, operation schema.Operation) error {
	if operation == schema.OperationView {
		return nil
	}
	beside := map[string]jsontext.Value{}
	for _, entry := range entries {
		if !entry.RendersHTML || entry.IsHiddenOn(operation) || access.IsHidden(entry.Name) {
			continue
		}
		at := slices.IndexFunc(inputs, func(input Input) bool { return input.Field.Column == entry.Name && ShownOn(operation)(input) })
		if at < 0 {
			continue
		}
		if html := values[entry.Name]; html.Kind() == '"' && !inputs[at].Translatable {
			beside[entry.Name] = html
		}
		delete(values, entry.Name)
	}
	if len(beside) == 0 {
		return nil
	}
	encoded, err := json.Marshal(beside, json.Deterministic(true))
	values[schema.RecordHTML] = encoded

	return err
}

// MarkupProblem says which of entries, those of owner, a form of its own
// values, shows Markdown or HTML, which only a record's pages render.
func MarkupProblem(entries []Entry, owner string) error {
	for _, entry := range entries {
		if entry.RendersHTML {
			return fmt.Errorf("%s can't show the %s entry's Markdown or HTML, which only a record's pages render: move the entry out, or show its text", owner, entry.Name)
		}
		if err := MarkupProblem(entry.Items, owner); err != nil {
			return err
		}
	}

	return nil
}

// AddEntry records entry, which the form or the infolist that binds it
// takes with TakeEntries.
func (p *Probe) AddEntry(entry Entry) {
	p.entries = append(p.entries, entry)
}

// TakeEntries returns the entries bound since the last call, and forgets
// them.
func (p *Probe) TakeEntries() []Entry {
	entries := p.entries
	p.entries = nil

	return entries
}

// Masks returns the access that hides the names that entries compute, and
// those of the items that they repeat. The record's own value of such a name
// may be what its function masks.
func Masks(entries []Entry) Access {
	return namesOf(entries, Entry.IsComputed)
}

func namesOf(entries []Entry, picks func(entry Entry) bool) Access {
	names := Access{hidden: map[string]bool{}, items: map[string]Access{}}
	for _, entry := range entries {
		if picks(entry) {
			names.hidden[entry.Name] = true
		}
		if items := namesOf(entry.Items, picks); items.isRestricted() {
			names.items[entry.Name] = names.items[entry.Name].Hiding(items)
		}
	}

	return names
}

// Refusable returns the access that hides every name that a VisibleFunc of
// entries might refuse, and those of the items that they repeat.
func Refusable(entries []Entry) Access {
	return namesOf(entries, func(entry Entry) bool { return entry.VisibleOn != nil })
}

// HideRefused removes from values, what a program reads of record, each name
// whose entry's VisibleFunc refuses the record, and from each item of a list
// that entries repeat, those whose own refuses the item. whole is the record's
// attributes. Unless values are the record's own, a list that differs from
// the record's may hold other items or another order, so each of its items
// loses every name that a VisibleFunc might refuse.
func HideRefused(entries []Entry, record any, whole, values schema.ResourceRecord, own bool) error {
	for _, entry := range entries {
		if entry.VisibleOn != nil && !entry.VisibleOn(record) {
			delete(values, entry.Name)
			continue
		}
		refusable := Refusable(entry.Items)
		var list []schema.ResourceRecord
		if !refusable.isRestricted() || json.Unmarshal(values[entry.Name], &list) != nil || len(list) == 0 {
			continue
		}
		var items []any
		var wholes []schema.ResourceRecord
		if (own || SameJSON(values[entry.Name], whole[entry.Name])) && json.Unmarshal(whole[entry.Name], &wholes) == nil {
			var err error
			if items, err = entry.Repeated(record, whole); err != nil {
				return err
			}
		}
		for i, item := range list {
			if len(items) != len(list) || len(wholes) != len(list) {
				refusable.Hide(item)
				continue
			}
			if err := HideRefused(entry.Items, items[i], wholes[i], item, own); err != nil {
				return err
			}
		}
		encoded, err := json.Marshal(list, json.Deterministic(true))
		if err != nil {
			return err
		}
		values[entry.Name] = encoded
	}

	return nil
}

// InfolistAccess is what one user may see of an infolist on every record, as
// data: what the request makes of its layouts, and the entries that their
// VisibleFor hides. The pages that show no record, and a modal's or a row's
// entries before their record loads, send the infolist so.
type InfolistAccess struct {
	Adjusted Adjusted        `json:"adjusted,omitzero"`
	Hidden   map[string]bool `json:"hidden,omitempty"`
}

// ResolveInfolistAccess asks the abilities of infolist's layouts and entries
// about the user on ctx.
func ResolveInfolistAccess(ctx context.Context, infolist *Infolist) (InfolistAccess, error) {
	adjusted, err := ResolveAdjustments(ctx, infolist.Adjustments)
	if err != nil {
		return InfolistAccess{}, err
	}
	access := InfolistAccess{Adjusted: adjusted}
	for _, entry := range infolist.Entries {
		if entry.VisibleFor == nil {
			continue
		}
		visible, err := entry.VisibleFor.Allows(ctx)
		if err != nil {
			return InfolistAccess{}, err
		}
		if !visible {
			if access.Hidden == nil {
				access.Hidden = map[string]bool{}
			}
			access.Hidden[entry.Name] = true
		}
	}

	return access, nil
}

// Infolist returns declared, the infolist as it was bound, as the user sees
// it.
func (a InfolistAccess) Infolist(declared schema.Infolist) (schema.Infolist, error) {
	adjusted, err := a.Adjusted.Form(schema.Form{Columns: declared.Columns, Components: declared.Components})
	if err != nil {
		return schema.Infolist{}, err
	}
	components, err := ShownComponents(adjusted.Components, a.Hidden, nil)

	return schema.Infolist{Columns: declared.Columns, Components: components}, err
}

// ShownComponents returns components without the hidden entries and the
// layouts that they leave empty, with each entry's suffix action of
// actions.
func ShownComponents(components []schema.Component, hidden map[string]bool, actions map[string]schema.EntryAction) ([]schema.Component, error) {
	if len(hidden) == 0 && len(actions) == 0 {
		return components, nil
	}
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
		kept, err := ShownComponents(children, hidden, actions)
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
