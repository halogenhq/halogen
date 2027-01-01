package entries

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// Infolist lays a record's entries out on its resource's View page, in the
// form's layouts: sections, a lazy one among them, fieldsets, grids, groups
// and tabs. It holds no field.
type Infolist struct {
	infolistBinding

	components []form.Component
	columns    schema.Responsive[int]
}

// New returns an infolist of components, entries and layouts of them, laid
// out in as many of four columns as keep 14rem each:
//
//	entries.New(entries.NewTextEntry(&p.Title), form.NewSection("Activity").Lazy().Schema(…))
func New(components ...form.Component) *Infolist {
	i := &Infolist{components: components, columns: grid.Columns(4)}
	i.infolistBinding = bind.Placed(i.bindInfolist)

	return i
}

// Its own name keeps the binding's type out of the documentation.
type infolistBinding = bind.InfolistBinding

// Columns lays the components out in columns, as a form's Columns does. A
// short fact, such as a text, an icon or a progress bar, takes one of them
// unless it sets its ColumnSpan. Rich text, a list, clamped text, code,
// key-value pairs, repeated records and a layout take the whole row.
func (i *Infolist) Columns(columns int) *Infolist {
	i.columns = grid.Columns(columns)

	return i
}

// ResponsiveColumns lays the components out in columns by the container's
// size.
func (i *Infolist) ResponsiveColumns(columns schema.Responsive[int]) *Infolist {
	i.columns = grid.Counts(columns)

	return i
}

func (i *Infolist) bindInfolist(probe *bind.Probe) (bind.Infolist, error) {
	return form.New(i.components...).BindInfolistLayout(probe, "the infolist", i.columns)
}
