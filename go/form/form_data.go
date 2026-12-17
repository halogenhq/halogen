package form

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
//	resource.MutateBeforeCreate(func(ctx context.Context, data *form.FormData[models.Post]) error {
//		post := data.Record()
//		if excerpt, _ := data.Get(&post.Excerpt); excerpt == nil {
//			data.Set(&post.Excerpt, new("By "+auth.User[models.User](ctx).Name))
//		}
//		return nil
//	})
//
// A write takes the columns of the form's fields alone, so a value set for a
// column that no field writes goes nowhere. Get and Set take the fields of
// the form's extra input too, as [Extra] returns it. A pointer to anything
// else fails the write.
type FormData[M any] struct {
	record *M
	values *bind.FormValues
}

// NewFormData returns the form's values on record, which hold none of its
// fields until Set sets one, as a test gives a record store the data that a
// save would:
//
//	data := form.NewFormData(&stores.Image{})
//	data.Set(&data.Record().Name, "hanoi-2026.png")
func NewFormData[M any](record *M) *FormData[M] {
	return BindFormData(record, &bind.FormValues{Field: func(column string) (bind.Input, bool) {
		return bind.Input{Field: bind.Field{Column: column}}, true
	}})
}

// BindFormData returns the values of record that values hold, which the panel
// reads back once a hook has changed them.
func BindFormData[M any](record *M, values *bind.FormValues) *FormData[M] {
	if values.Probe == nil {
		values.Probe = bind.ProbeOf(record)
		if values.Extra != nil {
			values.Probe.WithExtra(bind.ProbeOf(values.Extra))
		}
	}

	return &FormData[M]{record: record, values: values}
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
	column, err := d.values.Probe.ResolveWriteOnly(field)
	if err != nil {
		d.values.Err = errors.Join(d.values.Err, err)
		var zero V
		return zero, false
	}

	return *field, d.has(column)
}

// Set sets the field of Record that field points to to value, which the
// write takes when a field of the form writes its column.
func (d *FormData[M]) Set[V any](field *V, value V) {
	column, err := d.values.Probe.ResolveWriteOnly(field)
	if err != nil {
		d.values.Err = errors.Join(d.values.Err, err)
		return
	}
	*field = value
	switch {
	case d.has(column):
		return
	case column.Extra:
		d.values.Filled = append(d.values.Filled, column.Column)
		return
	case d.values.Field == nil:
		return
	}
	if input, ok := d.values.Field(column.Column); ok {
		d.values.Written = append(d.values.Written, input)
	}
}

func (d *FormData[M]) has(field bind.Field) bool {
	if field.Extra {
		return slices.Contains(d.values.Filled, field.Column)
	}

	return slices.ContainsFunc(d.values.Written, func(input bind.Input) bool { return input.Field.Column == field.Column })
}
