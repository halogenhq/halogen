package form

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"reflect"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// Radio is a field that chooses one of its options, all shown at once as
// radio buttons.
type Radio struct {
	field[*Radio]
	choices

	descriptions optionTexts
	cards        bool
	icons        map[string]schema.Icon
	inline       bool
}

// NewRadio returns a choice of the value of the column of field, a pointer
// to a field of the probe that the resource's form function receives, among
// options that a setter gives:
//
//	form.NewRadio(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published"))
func NewRadio[V any](field *V) *Radio {
	r := &Radio{}
	r.field = newField(r, field)

	return r
}

// Options adds options after those that the radio offers, in the order
// the radio shows them.
func (r *Radio) Options(options ...SelectOption) *Radio {
	r.options = append(r.options, shownOptions(options, &r.optionKeys)...)
	r.fixed = true

	return r
}

// EnumOptions adds an option for each of values, such as each constant of
// an enum type, labelled by their Label method.
func (r *Radio) EnumOptions[E i18n.Labeled[T], T i18n.Words](values ...E) *Radio {
	for _, value := range values {
		r.options = append(r.options, enumOption(value, &r.optionKeys))
	}
	r.fixed = true

	return r
}

// OptionsFunc finds the options from the values of fields, other fields of
// the form, as [Select.OptionsFunc] does. The radio shows every one of
// them, so keep a long list for a select:
//
//	form.NewRadio(&p.Method).OptionsFunc(func(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
//		return methodsOf(ctx, parents[0])
//	}, &p.Country)
func (r *Radio) OptionsFunc(options func(ctx context.Context, parents []string) ([]schema.SelectOption, error), fields ...any) *Radio {
	r.dependentOptions = dependentOptions{optionsFunc: options, optionsFrom: fields}

	return r
}

// Boolean chooses Yes or No for a bool column.
func (r *Radio) Boolean() *Radio {
	r.boolean = true

	return r
}

// Descriptions shows a line under the labels of the options of their values.
func (r *Radio) Descriptions[T i18n.Words](given map[string]T) *Radio {
	r.descriptions = optionTextsOf("descriptions", given)

	return r
}

// Cards draws each option as a card, with its icon, its label and its
// description. The whole card chooses it, and Columns sets cards beside each
// other.
func (r *Radio) Cards() *Radio {
	r.cards = true

	return r
}

// Icons shows an icon on the cards of the options of their values, which
// needs Cards.
func (r *Radio) Icons(icons map[string]schema.Icon) *Radio {
	r.icons = icons

	return r
}

// EnumIcons shows an icon on the card of each of values, such as each
// constant of an enum type, from their Icon method.
func (r *Radio) EnumIcons[E schema.Iconed](values ...E) *Radio {
	return r.Icons(byOption(values, E.Icon))
}

func (r *Radio) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	return disabling{r.values(), r.disabledFunc}.props(r.descriptions.requestOwnProps())
}

// Inline lays the options out in a row rather than stacked.
func (r *Radio) Inline() *Radio {
	r.inline = true

	return r
}

// Columns lays the options out in as many of columns as their container
// fits, each at least 14rem wide.
func (r *Radio) Columns(columns int) *Radio {
	r.columns = columnsOf(columns)

	return r
}

// ResponsiveColumns lays the options out in columns that follow their
// container's size.
func (r *Radio) ResponsiveColumns(columns schema.Responsive[int]) *Radio {
	r.columns = new(grid.Counts(columns))

	return r
}

// GridDirection fills the columns down, column by column, with
// schema.GridDirectionColumn, rather than across.
func (r *Radio) GridDirection(direction schema.GridDirection) *Radio {
	r.gridDirection = direction

	return r
}

// DisabledOptionsFunc shows the options whose values disabled reports
// without letting the user choose them, which the panel refuses too. The
// panel asks it on each request, with the request's ctx, which carries its
// user and locale.
func (r *Radio) DisabledOptionsFunc(disabled func(ctx context.Context, value string) bool) *Radio {
	r.disabledFunc = disabled

	return r
}

// Default sets the value the create page starts with, one of the options,
// which a create also writes when the request leaves the field out.
func (r *Radio) Default(value any) *Radio {
	r.setDefault(value)

	return r
}

func (r *Radio) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(r.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	if bind.IsList(column.Type) {
		problems = append(problems, fmt.Errorf("the %s radio chooses one value, but its column, of type %s, holds a list: use a CheckboxList", column.Column, column.Type))
	}
	if r.boolean && (valueType(column.Type).Kind() != reflect.Bool || r.fixed) {
		problems = append(problems, fmt.Errorf("the %s radio chooses Yes or No, which needs a bool column and no options", column.Column))
	}
	if !r.boolean && !r.fixed && r.optionsFunc == nil {
		problems = append(problems, fmt.Errorf("the %s radio names no source of options: call Options, EnumOptions, Boolean or OptionsFunc", column.Column))
	}
	problems = append(problems, r.check(column.Column, column.Type, map[string]map[string]bool{"description": keysOf(r.descriptions.words), "icon": keysOf(r.icons)})...)
	var own []validation.Rule
	switch {
	case r.boolean:
		own = r.booleanRules()
	case r.optionsFunc == nil:
		own = []validation.Rule{r.rule()}
	}
	r.needsChoice = needsChoice(column.Type, r.values()...)
	resolved, err := r.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if resolved.base.Default, err = bind.OptionValue(resolved.base.Default); err != nil {
		problems = append(problems, err)
	}
	if r.optionsFunc == nil {
		problems = append(problems, defaultProblem(column.Column, resolved.base.Default, r.values()))
	}
	input := resolved.input
	input.Choice = true
	withoutEmptyChoice(&input, column.Type, r.values())
	optionsFrom, err := r.follow(probe, column.Column, &input)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	radio := &schema.Radio{
		FieldBase:     resolved.base,
		Columns:       r.columns,
		Descriptions:  r.descriptions.words,
		GridDirection: r.gridDirection,
		Icons:         iconsOfCards(r.cards, r.icons),
		Options:       r.options,
		OptionsFrom:   optionsFrom,
	}
	setFlags(map[**bool]bool{&radio.Boolean: r.boolean, &radio.Cards: r.cards, &radio.Inline: r.inline, &radio.Nullable: isNullable(column.Type)})
	component, err := schema.ComponentOf(schema.BuiltinComponent{Radio: radio})

	return component, []bind.Input{input}, err
}

// A plain radio button or checkbox has no place for an icon.
func iconsOfCards(cards bool, icons map[string]schema.Icon) map[string]schema.Icon {
	if !cards {
		return nil
	}

	return icons
}

func keysOf[V any](keyed map[string]V) map[string]bool {
	keys := map[string]bool{}
	for key := range maps.Keys(keyed) {
		keys[key] = true
	}

	return keys
}

func setFlags(flags map[**bool]bool) {
	for flag, on := range flags {
		if on {
			*flag = new(true)
		}
	}
}
