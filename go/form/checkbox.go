package form

import (
	"errors"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Checkbox is a field that checks a bool column on or off.
type Checkbox struct {
	field[*Checkbox]

	accepted bool
	declined bool
}

// NewCheckbox returns a checkbox that writes the bool column of field, a
// pointer to a field of the probe that the resource's form function
// receives, and starts unchecked unless Default checks it:
//
//	form.NewCheckbox(&p.Sponsored).Label("I disclose the sponsor").Accepted()
//
// A field that is itself a *bool, as one whose default the database sets,
// reads as unchecked while it is nil.
func NewCheckbox[V bool | *bool](field *V) *Checkbox {
	c := &Checkbox{}
	c.field = newField(c, field)

	return c
}

// Default starts the checkbox checked, on the create page.
func (c *Checkbox) Default(checked bool) *Checkbox {
	c.setDefault(checked)

	return c
}

// Accepted requires the checkbox checked, as for terms that the user agrees
// to.
func (c *Checkbox) Accepted() *Checkbox {
	c.accepted = true

	return c
}

// Declined requires the checkbox unchecked.
func (c *Checkbox) Declined() *Checkbox {
	c.declined = true

	return c
}

func (c *Checkbox) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	var own []validation.Rule
	switch {
	case c.accepted && c.declined:
		return schema.Component{}, nil, errors.New("a checkbox can't require both checked and unchecked: keep Accepted or Declined")
	case c.accepted:
		own = append(own, rule.Accepted)
	case c.declined:
		own = append(own, rule.Declined)
	}
	resolved, err := c.resolve(probe, append(own, sentBoolean)...)
	if err != nil {
		return schema.Component{}, nil, err
	}
	checkbox := &schema.Checkbox{FieldBase: resolved.base}
	if checkbox.Default == nil {
		checkbox.Default = []byte("false")
	}
	if c.accepted {
		checkbox.Accepted = new(true)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{Checkbox: checkbox})

	return component, []bind.Input{resolved.input}, err
}
