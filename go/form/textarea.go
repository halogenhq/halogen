package form

import (
	"errors"
	"reflect"
	"slices"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Textual is the type of a column that a [Textarea] edits: text, or a
// pointer to it for a nullable column, or the JSON column of a field that is
// Translatable.
type Textual interface {
	~string | *string | db.JSON[any] | *db.JSON[any]
}

// Textarea is a field that edits a column as several lines of text.
type Textarea struct {
	field[*Textarea]
	textCleaning[*Textarea]
	textRules[*Textarea]

	rows             int
	cols             int
	autosize         bool
	withoutGrammarly bool
}

// NewTextarea returns a field that edits the text column of field, a
// pointer to a field of the probe that the resource's form function
// receives:
//
//	form.NewTextarea(&p.Excerpt).Rows(3)
func NewTextarea[V Textual](field *V) *Textarea {
	t := &Textarea{}
	t.field = newField(t, field)
	t.localeMap = isLocaleMap(reflect.TypeFor[V]())
	t.textCleaning = textCleaning[*Textarea]{self: t}
	t.textRules = textRules[*Textarea]{self: t}

	return t
}

// Rows sets how many lines of text the input shows.
func (t *Textarea) Rows(rows int) *Textarea {
	t.rows = rows

	return t
}

// Cols sets how many characters wide the input is. Without it, the input
// fills its column.
func (t *Textarea) Cols(cols int) *Textarea {
	t.cols = cols

	return t
}

// Autosize grows the input with its text.
func (t *Textarea) Autosize() *Textarea {
	t.autosize = true

	return t
}

// WithoutGrammarly asks Grammarly's extension to leave the input alone, as
// for code or a log.
func (t *Textarea) WithoutGrammarly() *Textarea {
	t.withoutGrammarly = true

	return t
}

// Default sets the text the create page starts with, which a create also
// writes when the request leaves the field out.
func (t *Textarea) Default(text string) *Textarea {
	t.setDefault(text)

	return t
}

func (t *Textarea) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	resolved, err := t.resolve(probe, append(t.lengthRules(), t.checks...)...)
	if err := errors.Join(append(slices.Clone(t.invalid), err)...); err != nil {
		return schema.Component{}, nil, err
	}
	textarea := &schema.Textarea{FieldBase: resolved.base}
	if t.rows > 0 {
		textarea.Rows = new(t.rows)
	}
	if t.cols > 0 {
		textarea.Cols = new(t.cols)
	}
	if t.autosize {
		textarea.Autosize = new(true)
	}
	if t.withoutGrammarly {
		textarea.WithoutGrammarly = new(true)
	}
	textarea.MinLength, textarea.MaxLength = t.lengths()
	if isNullable(resolved.field.Type) {
		textarea.Nullable = new(true)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{Textarea: textarea})
	resolved.input.Clean = t.cleaner(isNullable(resolved.field.Type), false)
	resolved.input.AnyLength = t.maxLength == nil

	return component, []bind.Input{resolved.input}, err
}
