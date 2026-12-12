package bind

import (
	"context"

	"halogenhq.dev/halogen/schema"
)

// Entry is an entry of a form or an infolist as the panel reads it for each
// record: whether it shows, its state and the URL it links to.
type Entry struct {
	// Name is the entry's key in the record.
	Name string
	// HiddenOn is the pages that leave it out, its layouts' among them.
	HiddenOn []schema.Operation
	// Lazy is the key of the lazy section that holds it, or "" outside one.
	Lazy string
	// VisibleFor, when set, reports whether the user on ctx sees it, as its
	// own VisibleFor and its layouts' decide.
	VisibleFor func(ctx context.Context) (bool, error)
	// VisibleOn, when set, reports whether it shows on record.
	VisibleOn func(record any) bool
	// Relations is the relationships whose records its state reads, which
	// the page loads with the record.
	Relations []string
	// State returns its state on record, whose attributes, as the browser
	// receives them, are attributes.
	State func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error)
	// URL, when set, returns the URL that it links to on record, or "".
	URL func(record any) string
	// SuffixAction names the resource's record action that follows its
	// value, if any.
	SuffixAction string
	// SuffixURLAction is the URL action that follows its value, if any.
	SuffixURLAction *Action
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
// the users whom they show to, the lazy section that holds it and whether
// it is an infolist's rather than a form's.
type EntryPlace struct {
	HiddenOn   []schema.Operation
	VisibleFor []func(ctx context.Context) (bool, error)
	Lazy       string
	Infolist   bool
}

// Infolist is a bound infolist: its schema, its entries, and what its
// layouts change for each request.
type Infolist struct {
	Schema      schema.Infolist
	Entries     []Entry
	Adjustments []Adjustment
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
