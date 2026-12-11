package form

import (
	"errors"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Toggle is a field that switches a bool column on or off.
type Toggle struct {
	field[*Toggle]

	onIcon, offIcon   schema.Icon
	onColor, offColor schema.Color
	withoutInline     bool
	accepted          bool
	declined          bool
}

// NewToggle returns a switch that writes the bool column of field, a
// pointer to a field of the probe that the resource's form function
// receives, and starts off unless Default turns it on:
//
//	form.NewToggle(&p.Published)
func NewToggle(field *bool) *Toggle {
	t := &Toggle{}
	t.field = newField(t, field)

	return t
}

// Default starts the switch on, on the create page.
func (t *Toggle) Default(on bool) *Toggle {
	t.setDefault(on)

	return t
}

// OnIcon sets the icon in the switch's thumb while it is on.
func (t *Toggle) OnIcon(icon schema.Icon) *Toggle {
	t.onIcon = icon

	return t
}

// OffIcon sets the icon in the switch's thumb while it is off.
func (t *Toggle) OffIcon(icon schema.Icon) *Toggle {
	t.offIcon = icon

	return t
}

// OnColor sets the switch's color while it is on.
func (t *Toggle) OnColor(color schema.Color) *Toggle {
	t.onColor = color

	return t
}

// OffColor sets the switch's color while it is off.
func (t *Toggle) OffColor(color schema.Color) *Toggle {
	t.offColor = color

	return t
}

// WithoutInline puts the switch under its label rather than beside it.
func (t *Toggle) WithoutInline() *Toggle {
	t.withoutInline = true

	return t
}

// Accepted requires the switch on, as for terms that the user agrees to.
func (t *Toggle) Accepted() *Toggle {
	t.accepted = true

	return t
}

// Declined requires the switch off.
func (t *Toggle) Declined() *Toggle {
	t.declined = true

	return t
}

func (t *Toggle) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	var own []validation.Rule
	switch {
	case t.accepted && t.declined:
		return schema.Component{}, nil, errors.New("a toggle can't require both on and off: keep Accepted or Declined")
	case t.accepted:
		own = append(own, rule.Accepted)
	case t.declined:
		own = append(own, rule.Declined)
	}
	resolved, err := t.resolve(probe, append(own, rule.Boolean)...)
	if err != nil {
		return schema.Component{}, nil, err
	}
	toggle := &schema.Toggle{
		FieldBase: resolved.base,
		OnIcon:    t.onIcon,
		OffIcon:   t.offIcon,
		OnColor:   t.onColor,
		OffColor:  t.offColor,
	}
	if toggle.Default == nil {
		toggle.Default = []byte("false")
	}
	if t.withoutInline {
		toggle.Inline = new(false)
	}
	if t.accepted {
		toggle.Accepted = new(true)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{Toggle: toggle})

	return component, []bind.Input{resolved.input}, err
}
