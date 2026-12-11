package form

import (
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Textual is the type of a column that a [Textarea] edits: text, or a
// pointer to it for a nullable column.
type Textual interface {
	~string | *string
}

// Textarea is a field that edits a column as several lines of text.
type Textarea struct {
	field[*Textarea]
	textCleaning[*Textarea]

	rows             int
	cols             int
	autosize         bool
	disableGrammarly bool
	maxLength        int
	minLength        int
}

// NewTextarea returns a field that edits the text column of field, a
// pointer to a field of the probe that the resource's form function
// receives:
//
//	form.NewTextarea(&p.Excerpt).Rows(3)
func NewTextarea[V Textual](field *V) *Textarea {
	t := &Textarea{}
	t.field = newField(t, field)
	t.textCleaning = textCleaning[*Textarea]{self: t}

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
	t.disableGrammarly = true

	return t
}

// MaxLength limits the value to length characters, in the browser and in the
// panel's validation.
func (t *Textarea) MaxLength(length int) *Textarea {
	t.maxLength = length

	return t
}

// MinLength requires at least length characters, in the browser and in the
// panel's validation.
func (t *Textarea) MinLength(length int) *Textarea {
	t.minLength = length

	return t
}

// Default sets the text the create page starts with, which a create also
// writes when the request leaves the field out.
func (t *Textarea) Default(text string) *Textarea {
	t.setDefault(text)

	return t
}

func (t *Textarea) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	var own []validation.Rule
	if t.minLength > 0 {
		own = append(own, rule.Min(t.minLength))
	}
	if t.maxLength > 0 {
		own = append(own, rule.Max(t.maxLength))
	}
	resolved, err := t.resolve(probe, own...)
	if err != nil {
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
	if t.disableGrammarly {
		textarea.DisableGrammarly = new(true)
	}
	if t.maxLength > 0 {
		textarea.MaxLength = new(int64(t.maxLength))
	}
	if t.minLength > 0 {
		textarea.MinLength = new(int64(t.minLength))
	}
	if isNullable(resolved.field.Type) {
		textarea.Nullable = new(true)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{Textarea: textarea})
	resolved.input.Clean = t.cleaner(isNullable(resolved.field.Type), false)

	return component, []bind.Input{resolved.input}, err
}
