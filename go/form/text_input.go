package form

import (
	"reflect"
	"slices"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Scalar is the type of a column that a [TextInput] edits: text or a number,
// or a pointer to one for a nullable column.
type Scalar interface {
	~string | ~int | ~int32 | ~int64 | ~float64 |
		*string | *int | *int32 | *int64 | *float64
}

// TextInput is a field that edits a column as a line of text.
type TextInput struct {
	field       any
	label       string
	required    bool
	requiredOn  []halogen.Operation
	disabled    bool
	disabledOn  []halogen.Operation
	hiddenOn    []halogen.Operation
	maxLength   int
	placeholder string
	helperText  string
}

// NewTextInput returns a field that edits the column of field, a pointer to
// a field of the probe that the resource's form function receives:
//
//	form.NewTextInput(&p.Name)
//
// Its label derives from the column's name, "Name" for name.
func NewTextInput[V Scalar](field *V) *TextInput {
	return &TextInput{field: field}
}

// Label sets the field's label in place of the one its column's name gives.
func (t *TextInput) Label(label string) *TextInput {
	t.label = label

	return t
}

// Required requires a value on every page the field is on.
func (t *TextInput) Required() *TextInput {
	t.required = true

	return t
}

// RequiredOn requires a value on the pages of operations alone, such as a
// password that the edit page may leave as it is:
//
//	form.NewTextInput(&u.Password).RequiredOn(halogen.OperationCreate)
func (t *TextInput) RequiredOn(operations ...halogen.Operation) *TextInput {
	t.requiredOn = append(t.requiredOn, operations...)

	return t
}

// Disabled shows the field without letting the user change it, and the
// panel never writes it, whatever value a request carries for it.
func (t *TextInput) Disabled() *TextInput {
	t.disabled = true

	return t
}

// DisabledOn disables the field on the pages of operations alone.
func (t *TextInput) DisabledOn(operations ...halogen.Operation) *TextInput {
	t.disabledOn = append(t.disabledOn, operations...)

	return t
}

// HiddenOn hides the field on the pages of operations, where the panel never
// writes it.
func (t *TextInput) HiddenOn(operations ...halogen.Operation) *TextInput {
	t.hiddenOn = append(t.hiddenOn, operations...)

	return t
}

// MaxLength limits the value to length characters, in the browser and in the
// panel's validation.
func (t *TextInput) MaxLength(length int) *TextInput {
	t.maxLength = length

	return t
}

// Placeholder sets the text that the empty field shows.
func (t *TextInput) Placeholder(placeholder string) *TextInput {
	t.placeholder = placeholder

	return t
}

// HelperText sets the text below the field that says what it holds.
func (t *TextInput) HelperText(text string) *TextInput {
	t.helperText = text

	return t
}

func (t *TextInput) bind(probe *bind.Probe) (schema.Component, bind.Input, error) {
	field, err := probe.Resolve(t.field)
	if err != nil {
		return schema.Component{}, bind.Input{}, err
	}
	label := t.label
	if label == "" {
		label = field.Label()
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{TextInput: t.schema(field, label)})
	if err != nil {
		return schema.Component{}, bind.Input{}, err
	}

	return component, t.input(field, label), nil
}

func (t *TextInput) schema(field bind.Field, label string) *schema.TextInput {
	input := &schema.TextInput{
		FieldBase: schema.FieldBase{
			Name:       field.Column,
			Label:      label,
			Required:   t.required,
			RequiredOn: t.requiredOn,
			HiddenOn:   t.hiddenOn,
			DisabledOn: t.disabledOn,
		},
	}
	if t.disabled {
		input.Disabled = new(true)
	}
	if t.placeholder != "" {
		input.Placeholder = new(t.placeholder)
	}
	if t.helperText != "" {
		input.HelperText = new(t.helperText)
	}
	if t.maxLength > 0 {
		input.MaxLength = new(int64(t.maxLength))
	}
	if field.Type.Kind() == reflect.Pointer {
		input.Nullable = new(true)
	}

	return input
}

// input returns what the field writes: its column, from a value that its
// rules pass, on every page where it shows enabled.
func (t *TextInput) input(field bind.Field, label string) bind.Input {
	var rules []validation.Rule
	if t.required {
		rules = append(rules, rule.Required)
	}
	if t.maxLength > 0 {
		rules = append(rules, rule.Max(t.maxLength))
	}
	unwritten := slices.Concat(t.hiddenOn, t.disabledOn)
	if t.disabled {
		unwritten = []halogen.Operation{halogen.OperationCreate, halogen.OperationEdit, halogen.OperationView}
	}

	return bind.Input{Field: field, Label: label, Rules: rules, RequiredOn: t.requiredOn, Unwritten: unwritten}
}
