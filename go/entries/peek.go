package entries

import (
	"errors"

	"halogenhq.dev/halogen/internal/bind"
)

// Peek chooses which entries of a related resource's infolist a peek at its
// record shows, in their order. Each keeps the label, the look and the access
// that the infolist gives it, and the panel fails to boot when the infolist
// has no such entry.
type Peek struct {
	peekBinding

	entries []func(probe *bind.Probe) (string, error)
}

// Its own name keeps the binding's type out of the documentation.
type peekBinding = bind.PeekBinding

// NewPeek returns a peek of the entries of fields, pointers to the fields of
// the related model's probe:
//
//	table.NewTextColumn(&c.Post.Title).PeekFunc(func(p *models.Post) *entries.Peek {
//		return entries.NewPeek(&p.Title, &p.Status, &p.Author.Name)
//	})
func NewPeek(fields ...any) *Peek {
	p := &Peek{}
	p.peekBinding = bind.Placed(p.bindPeek)

	return p.Entries(fields...)
}

// Entries shows the entries of fields, too.
func (p *Peek) Entries(fields ...any) *Peek {
	for _, ptr := range fields {
		p.entries = append(p.entries, func(probe *bind.Probe) (string, error) {
			related, column, err := probe.Related(ptr)
			if err != nil {
				return "", err
			}
			if related != nil {
				relation, err := probe.Relation(related)
				return relation.Name + "__" + column, err
			}
			field, err := probe.Resolve(ptr)
			return field.Column, err
		})
	}

	return p
}

// Relationship shows the entry that NewRelationshipTextEntry(relation,
// column) declares.
func (p *Peek) Relationship[R, V any](relation *[]R, column func(record *R) *V) *Peek {
	name, problem := bind.ColumnBy(column)
	p.entries = append(p.entries, func(probe *bind.Probe) (string, error) {
		related, err := probe.Relation(relation)
		return related.Name + "__" + name, errors.Join(problem, err)
	})

	return p
}

// Named shows the entry named name, for one that no field holds: a computed
// entry, or an aggregate such as comments_count.
func (p *Peek) Named(name string) *Peek {
	p.entries = append(p.entries, func(*bind.Probe) (string, error) { return name, nil })

	return p
}

func (p *Peek) bindPeek(probe *bind.Probe) ([]string, error) {
	var names []string
	var problems []error
	for _, entry := range p.entries {
		name, err := entry(probe)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		names = append(names, name)
	}

	return names, errors.Join(problems...)
}
