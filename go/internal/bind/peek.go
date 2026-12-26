package bind

import (
	"errors"
	"fmt"
	"reflect"
)

// Peek is what a column or an entry of a relationship shows of its related
// record in a card, as its builder declares it.
type Peek struct {
	// Model is the model whose entries Choose chooses, or nil for a peek at
	// every entry.
	Model  reflect.Type
	Choose func() ([]string, error)
}

// PeekFuncOf returns the peek whose entries choose names over a probe of M.
func PeekFuncOf[M any](choose func(p *M) PeekBinder) *Peek {
	return &Peek{Model: reflect.TypeFor[M](), Choose: func() ([]string, error) {
		probe, p := NewProbe[M]()
		return choose(p).BindPeek(probe)
	}}
}

// RelatedPeek is a column or an entry that peeks at the record of Model that
// the relationship at Index relates to each record.
type RelatedPeek struct {
	RelatedLink

	// Entries are the names of the entries of the related resource's infolist
	// that it shows, in their order, or nil for those outside its lazy
	// sections.
	Entries []string
}

// Bind returns what p peeks at from the column or the entry that what names,
// whose name is name, through relation of probe's model.
func (p *Peek) Bind(probe *Probe, relation Relation, what, name string) (*RelatedPeek, error) {
	if probe.Type().FieldByIndex(relation.Index).Type.Kind() == reflect.Slice {
		return nil, fmt.Errorf("%s can't peek at its related record: the %s relationship relates several records. Peek from a relationship to one record, or drop Peek", what, relation.Name)
	}
	peek := &RelatedPeek{RelatedLink: RelatedLink{Name: name, Model: relation.Related, Index: relation.Index}}
	if p.Choose == nil {
		return peek, nil
	}
	if p.Model != relation.Related {
		return nil, fmt.Errorf("%s's PeekFunc chooses entries of a *%s, but its relationship relates a *%s: write it over *%s", what, p.Model.Name(), relation.Related.Name(), relation.Related.Name())
	}
	entries, err := p.Choose()
	if err == nil && len(entries) == 0 {
		err = errors.New("it chooses no entry: name one, or take Peek")
	}
	if err != nil {
		return nil, fmt.Errorf("%s's PeekFunc: %w", what, err)
	}
	peek.Entries = entries

	return peek, nil
}
