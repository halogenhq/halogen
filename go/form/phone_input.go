package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/phone"
	"halogenhq.dev/halogen/schema"
)

// PhoneInput is a phone number input: it stores the number in E.164, such as
// +842438260199, in a text column, shows it grouped as people write it, and
// picks its country from a searchable list. It refuses a text that isn't a
// valid number, by the numbering plans of libphonenumber, and one with an
// extension, which E.164 has no place for.
//
// A text column's and a text entry's Phone show the number with a link that
// calls it.
type PhoneInput struct {
	field[*PhoneInput]

	numbers      phone.Numbers
	format       schema.PhoneFormat
	autocomplete schema.Autocomplete
}

// NewPhoneInput returns an input of the phone number that the text column of
// field holds, a pointer to a field of the probe that the resource's form
// function receives:
//
//	form.NewPhoneInput(&v.Phone).DefaultCountry("VN").Only("VN", "SG", "TH")
func NewPhoneInput[V any](field *V) *PhoneInput {
	p := &PhoneInput{}
	p.field = newField(p, field)

	return p
}

// DefaultCountry reads a number without a calling code as one of country, an
// ISO 3166-1 alpha-2 code such as VN, which the input also starts with.
// Without it, a number needs its calling code, as in +84 24 3826 0199, unless
// the user picks a country.
func (p *PhoneInput) DefaultCountry(country string) *PhoneInput {
	p.numbers.DefaultCountry = country

	return p
}

// Only takes the numbers of country and more alone, as ISO 3166-1 alpha-2
// codes, in the order that the picker offers them.
func (p *PhoneInput) Only(country string, more ...string) *PhoneInput {
	p.numbers.Only = append([]string{country}, more...)

	return p
}

// Format shows the number in format, schema.PhoneFormatInternational unless
// it says otherwise. The column holds E.164 either way.
func (p *PhoneInput) Format(format schema.PhoneFormat) *PhoneInput {
	p.format = format

	return p
}

// Autocomplete sets what the browser may fill the input with,
// schema.AutocompleteTel unless it says otherwise. Turn it off with
// schema.AutocompleteOff for a number that isn't the user's own.
func (p *PhoneInput) Autocomplete(token schema.Autocomplete) *PhoneInput {
	p.autocomplete = token

	return p
}

// Default sets the number the create page starts with, in E.164, which a
// create also writes when the request leaves the field out.
func (p *PhoneInput) Default(number string) *PhoneInput {
	p.setDefault(number)

	return p
}

func (p *PhoneInput) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(p.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	if valueType(column.Type).Kind() != reflect.String {
		problems = append(problems, fmt.Errorf("the %s phone input writes a number's text, which its column, of type %s, can't hold: use a string column", column.Column, column.Type))
	}
	if err := p.countryProblem(); err != nil {
		problems = append(problems, fmt.Errorf("the %s phone input %w", column.Column, err))
	}
	resolved, err := p.resolve(probe, dialable{numbers: p.numbers})
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	nullable := isNullable(column.Type)
	resolved.input.Describes = "A phone number in E.164, such as +842438260199."
	resolved.input.Clean = func(_ context.Context, value any) any {
		text, ok := value.(string)
		if !ok {
			return value
		}
		if text = p.numbers.Normalize(text); text == "" && nullable {
			return nil
		}

		return text
	}
	input := &schema.PhoneInput{
		FieldBase:      resolved.base,
		Countries:      p.numbers.Only,
		DefaultCountry: optional.Of(p.numbers.DefaultCountry),
	}
	if p.format != schema.PhoneFormatInternational {
		input.Format = p.format
	}
	if p.autocomplete != schema.AutocompleteTel {
		input.Autocomplete = p.autocomplete
	}
	setFlags(map[**bool]bool{&input.Nullable: nullable})
	component, err := schema.ComponentOf(schema.BuiltinComponent{PhoneInput: input})

	return component, []bind.Input{resolved.input}, err
}

func (p *PhoneInput) countryProblem() error {
	only, country := p.numbers.Only, p.numbers.DefaultCountry
	for i, code := range only {
		if !phone.IsCountry(code) {
			return fmt.Errorf("offers %q, which isn't the ISO 3166-1 alpha-2 code of a country with phone numbers", code)
		}
		if slices.Contains(only[:i], code) {
			return fmt.Errorf("offers %q twice", code)
		}
	}
	switch {
	case country == "":
		return nil
	case !phone.IsCountry(country):
		return fmt.Errorf("defaults to %q, which isn't the ISO 3166-1 alpha-2 code of a country with phone numbers", country)
	case len(only) > 0 && !slices.Contains(only, country):
		return fmt.Errorf("defaults to %q, which Only leaves out", country)
	}

	return nil
}

type dialable struct {
	numbers phone.Numbers
}

// Validate fails on a text that isn't a number that the input takes.
func (d dialable) Validate(ctx context.Context, field validation.Field) error {
	text, _ := field.Value.(string)
	if pointer, ok := field.Value.(*string); ok && pointer != nil {
		text = *pointer
	}
	if text == "" {
		return nil
	}
	if _, refusal := d.numbers.Read(text); refusal != "" {
		return &validation.Failure{Rule: "phone", Message: messages.Message(ctx, refusal)}
	}

	return nil
}
