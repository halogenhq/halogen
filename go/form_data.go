package halogen

import (
	"errors"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
)

// FormData is a form's values, typed by its model M: the values that a
// create or a save writes once its input is valid, which a resource's
// MutateBeforeCreate and MutateBeforeSave change before the record takes
// them, and the record that the edit and View pages start from, which its
// MutateBeforeFill changes. Each value is a field of Record, which Get and
// Set name by a pointer, such as a post's excerpt that a create fills in
// when the writer leaves it blank:
//
//	resource.MutateBeforeCreate(func(ctx context.Context, data *halogen.FormData[models.Post]) error {
//		post := data.Record()
//		if excerpt, _ := data.Get(&post.Excerpt); excerpt == nil {
//			data.Set(&post.Excerpt, new("By "+auth.User[models.User](ctx).Name))
//		}
//		return nil
//	})
//
// A write takes the columns of the form's fields alone, so a value set for a
// column that no field writes goes nowhere. A pointer that isn't to a column
// of Record fails the write.
type FormData[M any] struct {
	record *M
	probe  *bind.Probe
	// written are the fields whose values the write takes, or that the page
	// shows.
	written []bind.Input
	// field, when set, finds the form's field of a column that Set sets,
	// whose value the write takes from then on.
	field func(column string) (bind.Input, bool)
	err   error
}

// NewFormData returns the form's values on record, which hold none of its
// fields until Set sets one, as a test gives a record store the data that a
// save would:
//
//	data := halogen.NewFormData(&stores.Image{})
//	data.Set(&data.Record().Name, "hanoi-2026.png")
func NewFormData[M any](record *M) *FormData[M] {
	return newFormData(record, nil, func(column string) (bind.Input, bool) {
		return bind.Input{Field: bind.Field{Column: column}}, true
	})
}

// newFormData returns the values of record, of which written are the
// fields' that the write takes, and field finds the field of a column that
// Set adds to them, or nil when Set adds none.
func newFormData[M any](record *M, written []bind.Input, field func(column string) (bind.Input, bool)) *FormData[M] {
	return &FormData[M]{record: record, probe: bind.ProbeOf(record), written: written, field: field}
}

// Record returns the values as a record of the model, whose fields Get and
// Set take pointers to.
func (d *FormData[M]) Record() *M {
	return d.record
}

// Get returns the value of the field of Record that field points to, and
// whether the form has it: on a create or a save, whether the request sent
// it or a hook set it, and on the edit and View pages, whether a field of
// the form shows it.
func (d *FormData[M]) Get[V any](field *V) (V, bool) {
	column, err := d.probe.Resolve(field)
	if err != nil {
		d.err = errors.Join(d.err, err)
		var zero V
		return zero, false
	}

	return *field, d.has(column.Column)
}

// Set sets the field of Record that field points to to value, which the
// write takes when a field of the form writes its column.
func (d *FormData[M]) Set[V any](field *V, value V) {
	column, err := d.probe.Resolve(field)
	if err != nil {
		d.err = errors.Join(d.err, err)
		return
	}
	*field = value
	if d.field == nil || d.has(column.Column) {
		return
	}
	if input, ok := d.field(column.Column); ok {
		d.written = append(d.written, input)
	}
}

// has reports whether the values hold a field of column.
func (d *FormData[M]) has(column string) bool {
	return slices.ContainsFunc(d.written, func(input bind.Input) bool { return input.Field.Column == column })
}
