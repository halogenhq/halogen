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
	components []form.Component
	columns    schema.Responsive[int]
}

// New returns an infolist of components, entries and layouts of them, laid
// out in two columns from a medium container:
//
//	entries.New(entries.NewTextEntry(&p.Title), form.NewSection("Activity").Lazy().Schema(…))
func New(components ...form.Component) *Infolist {
	return &Infolist{components: components, columns: grid.Columns(2)}
}

// Columns lays the components out in columns, as a form's Columns does.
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

// BindInfolist binds the infolist over probe.
func (i *Infolist) BindInfolist(probe *bind.Probe) (bind.Infolist, error) {
	return form.BindInfolist(probe, "the infolist", i.columns, i.components)
}
