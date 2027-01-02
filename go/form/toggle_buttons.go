package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// ToggleButtons is a field that chooses among its options shown as buttons,
// each with its own color and icon. On a list column it chooses several.
type ToggleButtons struct {
	field[*ToggleButtons]
	choices

	colors             map[string]schema.Color
	icons              map[string]schema.Icon
	tooltips           optionTexts
	grouped            bool
	size               schema.ActionSize
	hiddenButtonLabels bool
	fullWidth          bool
	multiple           bool
}

// NewToggleButtons returns a choice of the value of the column of field, a
// pointer to a field of the probe that the resource's form function
// receives, among options that a setter gives. A list column, such as a
// db.JSON[[]string], chooses several:
//
//	form.NewToggleButtons(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")).Grouped()
func NewToggleButtons[V any](field *V) *ToggleButtons {
	t := &ToggleButtons{}
	t.field = newField(t, field)

	return t
}

// Multiple lets the user choose several options. The column must be a list,
// such as a db.JSON[[]string], which toggle buttons on such a column always
// write, so this states it where the form is read.
func (t *ToggleButtons) Multiple() *ToggleButtons {
	t.multiple = true

	return t
}

// Options adds options after those that the buttons offer, in the order
// the buttons show them.
func (t *ToggleButtons) Options(options ...SelectOption) *ToggleButtons {
	t.options = append(t.options, shownOptions(options, &t.optionKeys)...)
	t.fixed = true

	return t
}

// EnumOptions adds an option for each of values, such as each constant of
// an enum type, labelled by their Label method.
func (t *ToggleButtons) EnumOptions[E i18n.Labeled[T], T i18n.Words](values ...E) *ToggleButtons {
	for _, value := range values {
		t.options = append(t.options, enumOption(value, &t.optionKeys))
	}
	t.fixed = true

	return t
}

// OptionsFunc finds the options from the values of fields, other fields of
// the form, as [Select.OptionsFunc] does. The field shows a button for every one of
// them, so keep a long list for a select:
//
//	form.NewToggleButtons(&p.Method).OptionsFunc(func(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
//		return methodsOf(ctx, parents[0])
//	}, &p.Country)
func (t *ToggleButtons) OptionsFunc(options func(ctx context.Context, parents []string) ([]schema.SelectOption, error), fields ...any) *ToggleButtons {
	t.dependentOptions = dependentOptions{optionsFunc: options, optionsFrom: fields}

	return t
}

// Boolean chooses Yes or No for a bool column.
func (t *ToggleButtons) Boolean() *ToggleButtons {
	t.boolean = true

	return t
}

// Colors colors the button of each option of their values while it is
// chosen, in place of primary.
func (t *ToggleButtons) Colors(colors map[string]schema.Color) *ToggleButtons {
	t.colors = colors

	return t
}

// EnumColors colors the button of each of values while it is chosen, such as
// each constant of an enum type, by their Color method.
func (t *ToggleButtons) EnumColors[E schema.Colored](values ...E) *ToggleButtons {
	return t.Colors(byOption(values, E.Color))
}

// Icons shows an icon on the button of each option of their values.
func (t *ToggleButtons) Icons(icons map[string]schema.Icon) *ToggleButtons {
	t.icons = icons

	return t
}

// EnumIcons shows an icon on the button of each of values, such as each
// constant of an enum type, from their Icon method.
func (t *ToggleButtons) EnumIcons[E schema.Iconed](values ...E) *ToggleButtons {
	return t.Icons(byOption(values, E.Icon))
}

// Tooltips explains the button of each option of their values in a tooltip.
func (t *ToggleButtons) Tooltips[T i18n.Words](given map[string]T) *ToggleButtons {
	t.tooltips = optionTextsOf("tooltips", given)

	return t
}

func (t *ToggleButtons) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	return disabling{t.values(), t.disabledFunc}.props(t.tooltips.requestOwnProps())
}

// HiddenButtonLabels shows the buttons' icons alone, each named by its
// option's label and explained by its tooltip, so every option needs an
// icon and a tooltip.
func (t *ToggleButtons) HiddenButtonLabels() *ToggleButtons {
	t.hiddenButtonLabels = true

	return t
}

// Grouped joins the buttons into one control rather than spacing them
// apart.
func (t *ToggleButtons) Grouped() *ToggleButtons {
	t.grouped = true

	return t
}

// Size sets the buttons' size in place of a form control's, md.
func (t *ToggleButtons) Size(size schema.ActionSize) *ToggleButtons {
	t.size = size

	return t
}

// FullWidth stretches the buttons to fill the field's width.
func (t *ToggleButtons) FullWidth() *ToggleButtons {
	t.fullWidth = true

	return t
}

// Columns lays the buttons out in as many of columns as their container
// fits, each at least 14rem wide, rather than in a row that wraps.
func (t *ToggleButtons) Columns(columns int) *ToggleButtons {
	t.columns = columnsOf(columns)

	return t
}

// ResponsiveColumns lays the buttons out in columns that follow their
// container's size.
func (t *ToggleButtons) ResponsiveColumns(columns schema.Responsive[int]) *ToggleButtons {
	t.columns = new(grid.Counts(columns))

	return t
}

// GridDirection fills the columns down, column by column, with
// schema.GridDirectionColumn, rather than across.
func (t *ToggleButtons) GridDirection(direction schema.GridDirection) *ToggleButtons {
	t.gridDirection = direction

	return t
}

// DisabledOptionsFunc shows the buttons of the options whose values
// disabled reports without letting the user press them, which the panel
// refuses too. The panel asks it on each request, with the request's ctx,
// which carries its user and locale.
func (t *ToggleButtons) DisabledOptionsFunc(disabled func(ctx context.Context, value string) bool) *ToggleButtons {
	t.disabledFunc = disabled

	return t
}

// Default sets the value the create page starts with, one of the options or
// a list of them, which a create also writes when the request leaves the
// field out.
func (t *ToggleButtons) Default(value any) *ToggleButtons {
	t.setDefault(value)

	return t
}

func (t *ToggleButtons) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(t.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	multiple := bind.IsList(column.Type)
	if t.multiple && !multiple {
		problems = append(problems, fmt.Errorf("the %s toggle buttons choose several options, which needs a list column, such as a db.JSON[[]string]", column.Column))
	}
	if t.boolean && (valueType(column.Type).Kind() != reflect.Bool || t.fixed) {
		problems = append(problems, fmt.Errorf("the %s toggle buttons choose Yes or No, which needs a bool column and no options", column.Column))
	}
	if !t.boolean && !t.fixed && t.optionsFunc == nil {
		problems = append(problems, fmt.Errorf("the %s toggle buttons name no source of options: call Options, EnumOptions, Boolean or OptionsFunc", column.Column))
	}
	if t.hiddenButtonLabels && t.optionsFunc != nil {
		problems = append(problems, fmt.Errorf("the %s toggle buttons hide their labels, but OptionsFunc gives no icon to show instead: drop HiddenButtonLabels", column.Column))
	}
	problems = append(problems, t.check(column.Column, column.Type, map[string]map[string]bool{
		"color": keysOf(t.colors), "icon": keysOf(t.icons), "tooltip": keysOf(t.tooltips.words),
	})...)
	if t.hiddenButtonLabels {
		for _, value := range t.values() {
			if _, ok := t.icons[value]; !ok {
				problems = append(problems, fmt.Errorf("the option %q of the %s toggle buttons hides its label, so it needs an icon and a tooltip: set both with Icons and Tooltips", value, column.Column))
			} else if _, ok := t.tooltips.words[value]; !ok {
				problems = append(problems, fmt.Errorf("the option %q of the %s toggle buttons hides its label, so it needs an icon and a tooltip: set both with Icons and Tooltips", value, column.Column))
			}
		}
	}
	var own []validation.Rule
	if multiple {
		own = append(own, rule.List)
		t.defaultUnlessSet([]string{})
	}
	switch {
	case t.boolean:
		own = t.booleanRules()
	case t.optionsFunc == nil:
		own = append(own, t.rule())
	}
	t.needsChoice = needsChoice(column.Type, t.values()...)
	resolved, err := t.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if resolved.base.Default, err = bind.OptionValue(resolved.base.Default); err != nil {
		problems = append(problems, err)
	}
	if t.optionsFunc == nil {
		problems = append(problems, defaultProblem(column.Column, resolved.base.Default, t.values()))
	}
	input := resolved.input
	input.Choice = true
	input.Wire, input.Dehydrate = unwrapped(column.Type)
	withoutEmptyChoice(&input, column.Type, t.values())
	optionsFrom, err := t.follow(probe, column.Column, &input)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	buttons := &schema.ToggleButtons{
		FieldBase:     resolved.base,
		Colors:        t.colors,
		Columns:       t.columns,
		GridDirection: t.gridDirection,
		Icons:         t.icons,
		Options:       t.options,
		OptionsFrom:   optionsFrom,
		Size:          t.size,
		Tooltips:      t.tooltips.words,
	}
	setFlags(map[**bool]bool{
		&buttons.Boolean:            t.boolean,
		&buttons.FullWidth:          t.fullWidth,
		&buttons.Grouped:            t.grouped,
		&buttons.HiddenButtonLabels: t.hiddenButtonLabels,
		&buttons.Multiple:           multiple,
		&buttons.Nullable:           isNullable(column.Type),
	})
	component, err := schema.ComponentOf(schema.BuiltinComponent{ToggleButtons: buttons})

	return component, []bind.Input{input}, err
}
