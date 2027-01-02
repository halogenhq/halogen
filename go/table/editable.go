package table

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"net/netip"
	"reflect"
	"slices"
	"uuid"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type editable[Self any] struct {
	self              Self
	disabledModel     reflect.Type
	disabled          func(record any) bool
	withoutOptimistic bool
}

// DisabledFunc disables the control in the cell of each record for which
// disabled holds, which shows the record's value, and refuses a write of
// that cell with a 403, as for a comment in the trash:
//
//	table.NewSelectColumn(&c.Status).DisabledFunc(func(c *models.Comment) bool { return c.DeletedAt != nil })
//
// It runs on the server, over each row that the list reads and over the
// record that a write reaches.
func (e *editable[Self]) DisabledFunc[M any](disabled func(record *M) bool) Self {
	e.disabledModel = reflect.TypeFor[M]()
	e.disabled = func(record any) bool { return disabled(rows.As[M](record)) }

	return e.self
}

// WithoutOptimistic shows the new value only once the server saved it,
// rather than at once.
func (e *editable[Self]) WithoutOptimistic() Self {
	e.withoutOptimistic = true

	return e.self
}

func (e *editable[Self]) bindEditable(probe *bind.Probe, column string, editable bind.Editable) (bind.Editable, cellState, *bool, error) {
	var optimistic *bool
	if e.withoutOptimistic {
		optimistic = new(true)
	}
	if e.disabled == nil {
		return editable, nil, optimistic, nil
	}
	if e.disabledModel != probe.Type() {
		return editable, nil, optimistic, fmt.Errorf("the %s column's DisabledFunc takes a *%s, but the table lists %s: write it over *%s", column, e.disabledModel.Name(), probe.Model(), probe.Model())
	}
	disabled := e.disabled
	editable.Disabled = disabled
	cell := func(_ context.Context, record any) (*schema.CellState, error) {
		if !disabled(record) {
			return nil, nil
		}
		return &schema.CellState{Disabled: new(true)}, nil
	}

	return editable, cell, optimistic, nil
}

// ToggleColumn is a switch in each row that writes the record's boolean
// column as it is flipped:
//
//	table.NewToggleColumn(&p.Featured).OnIcon(schema.IconPin).OffIcon(schema.IconPinOff)
type ToggleColumn struct {
	column[*ToggleColumn]
	editable[*ToggleColumn]

	onIcon, offIcon   schema.Icon
	onColor, offColor schema.Color
}

// NewToggleColumn returns a switch that writes field's column, a bool.
func NewToggleColumn[V any](field *V) *ToggleColumn {
	c := &ToggleColumn{}
	c.column = newColumn(c, field)
	c.editable = editable[*ToggleColumn]{self: c}

	return c
}

// OnIcon sets the icon in the switch's thumb while it is on.
func (c *ToggleColumn) OnIcon(icon schema.Icon) *ToggleColumn {
	c.onIcon = icon

	return c
}

// OffIcon sets the icon in the switch's thumb while it is off.
func (c *ToggleColumn) OffIcon(icon schema.Icon) *ToggleColumn {
	c.offIcon = icon

	return c
}

// OnColor sets the switch's color while it is on, primary by default.
func (c *ToggleColumn) OnColor(color schema.Color) *ToggleColumn {
	c.onColor = color

	return c
}

// OffColor sets the switch's color while it is off, gray by default.
func (c *ToggleColumn) OffColor(color schema.Color) *ToggleColumn {
	c.offColor = color

	return c
}

func (c *ToggleColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolveEditable(probe)
	if err != nil {
		return bound{}, err
	}
	problems := []error{checkBoolean(shown.field)}
	editable, cell, optimistic, err := c.bindEditable(probe, shown.field.Column, bind.Editable{})
	problems = append(problems, err)
	toggle := &schema.ToggleColumn{
		ColumnBase: base, OnIcon: c.onIcon, OffIcon: c.offIcon, OnColor: c.onColor, OffColor: c.offColor,
		WithoutOptimistic: optimistic,
	}

	return bound{base: &toggle.ColumnBase, label: c.shownLabel(), source: shown, cell: cell, editable: &editable, builtin: schema.BuiltinColumn{ToggleColumn: toggle}}, errors.Join(problems...)
}

// CheckboxColumn is a checkbox in each row that writes the record's boolean
// column as it is checked:
//
//	table.NewCheckboxColumn(&p.CommentsEnabled).Label("Comments open")
type CheckboxColumn struct {
	column[*CheckboxColumn]
	editable[*CheckboxColumn]
}

// NewCheckboxColumn returns a checkbox that writes field's column, a bool.
func NewCheckboxColumn[V any](field *V) *CheckboxColumn {
	c := &CheckboxColumn{}
	c.column = newColumn(c, field)
	c.editable = editable[*CheckboxColumn]{self: c}

	return c
}

func (c *CheckboxColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolveEditable(probe)
	if err != nil {
		return bound{}, err
	}
	problems := []error{checkBoolean(shown.field)}
	editable, cell, optimistic, err := c.bindEditable(probe, shown.field.Column, bind.Editable{})
	problems = append(problems, err)
	checkbox := &schema.CheckboxColumn{ColumnBase: base, WithoutOptimistic: optimistic}

	return bound{base: &checkbox.ColumnBase, label: c.shownLabel(), source: shown, cell: cell, editable: &editable, builtin: schema.BuiltinColumn{CheckboxColumn: checkbox}}, errors.Join(problems...)
}

// SelectColumn is a select in each row that writes the record's column as
// an option is chosen. A write allows only the column's options but the
// disabled ones, and null on a nullable column:
//
//	table.NewSelectColumn(&c.Status).EnumOptions(models.CommentStatuses...)
type SelectColumn struct {
	column[*SelectColumn]
	editable[*SelectColumn]

	relationship                 func(*bind.Probe, bind.Field) (*bind.CellRelationship, error)
	choices                      []schema.SelectOption
	choiceKeys                   messages.Labels
	disabledOptions              func(ctx context.Context, value string) bool
	searchableOptions            bool
	placeholder                  string
	withoutSelectablePlaceholder bool
	swatch                       cells
}

// NewSelectColumn returns a select that writes field's column, text or a
// number, from the options that Options or EnumOptions set. A pointer
// column lets the user clear the choice.
func NewSelectColumn[V any](field *V) *SelectColumn {
	c := &SelectColumn{}
	c.column = newColumn(c, field)
	c.editable = editable[*SelectColumn]{self: c}

	return c
}

// Options sets the options, in the order the select shows them, as
// form.Option("draft", "Draft") gives each.
func (c *SelectColumn) Options(options ...form.SelectOption) *SelectColumn {
	for _, option := range options {
		c.choices = append(c.choices, c.choiceKeys.Option(option.Value, option.Label))
	}

	return c
}

// EnumOptions offers values, such as each constant of an enum type, labelled
// by their Label method.
func (c *SelectColumn) EnumOptions[E i18n.Labeled[T], T i18n.Words](values ...E) *SelectColumn {
	return c.Options(enumOptions[E, T](values)...)
}

// DisabledOptionsFunc shows each option whose value disabled reports
// without letting the user choose it, which a write refuses too. The panel
// asks it on each request, with the request's ctx, which carries its user
// and locale.
func (c *SelectColumn) DisabledOptionsFunc(disabled func(ctx context.Context, value string) bool) *SelectColumn {
	c.disabledOptions = disabled

	return c
}

// SearchableOptions lets the user filter the options by typing.
func (c *SelectColumn) SearchableOptions() *SelectColumn {
	c.searchableOptions = true

	return c
}

// Placeholder sets the text shown while nothing is chosen.
func (c *SelectColumn) Placeholder[T i18n.Words](placeholder T) *SelectColumn {
	var key *i18n.Label
	c.placeholder, key = messages.WordsOf(placeholder)
	c.texts.set("placeholder", key)

	return c
}

// ColorFunc shows a swatch of the color that color returns for each record
// before its choice, and none where it returns "". The list calls it on
// the server for each row, so it reads only what the resource's Query loads:
//
//	table.NewSelectColumn(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).
//		ColorFunc(func(p *models.Post) schema.Color { return p.Category.Swatch() })
func (c *SelectColumn) ColorFunc[M any](color func(record *M) schema.Color) *SelectColumn {
	c.swatch.over(reflect.TypeFor[M](), "ColorFunc")
	c.swatch.color = func(record any) schema.Color { return color(record.(*M)) }

	return c
}

// WithoutSelectablePlaceholder keeps the user from going back to no choice
// once one is made, even on a nullable column.
func (c *SelectColumn) WithoutSelectablePlaceholder() *SelectColumn {
	c.withoutSelectablePlaceholder = true

	return c
}

func (c *SelectColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolveEditable(probe)
	if err != nil {
		return bound{}, err
	}
	name := shown.field.Column
	var problems []error
	value := shown.field.Type
	nullable := value.Kind() == reflect.Pointer
	if nullable {
		value = value.Elem()
	}
	if !isScalarKind(value.Kind()) || value.Kind() == reflect.Bool || value.Kind() == reflect.Float32 || value.Kind() == reflect.Float64 {
		problems = append(problems, fmt.Errorf("the %s select column chooses text or an integer, which its column, whose type is %s, doesn't hold: use a ToggleColumn for a bool, or a TextInputColumn", name, shown.field.Type))
	}
	if c.relationship == nil && len(c.choices) == 0 {
		problems = append(problems, fmt.Errorf("the %s select column offers no options: set them with Options or EnumOptions", name))
	}
	selectColumn := &schema.SelectColumn{ColumnBase: base, Options: slices.Clone(c.choices)}
	values := make([]string, 0, len(c.choices))
	for _, option := range c.choices {
		if slices.Contains(values, option.Value) {
			problems = append(problems, fmt.Errorf("the %s select column has two options with the value %q: keep one", name, option.Value))
		}
		values = append(values, option.Value)
	}
	clears := nullable && !c.withoutSelectablePlaceholder
	if nullable {
		selectColumn.Nullable = new(true)
	}
	if c.searchableOptions {
		selectColumn.SearchableOptions = new(true)
	}
	if c.placeholder != "" {
		selectColumn.Placeholder = new(c.placeholder)
	}
	if c.withoutSelectablePlaceholder {
		selectColumn.WithoutSelectablePlaceholder = new(true)
	}
	written := bind.Editable{Options: values, Clears: clears, Choice: true}
	if disabled := c.disabledOptions; disabled != nil {
		written.DisabledOptions = func(ctx context.Context) []string {
			return slices.DeleteFunc(slices.Clone(values), func(value string) bool { return !disabled(ctx, value) })
		}
	}
	editable, cell, optimistic, err := c.bindEditable(probe, name, written)
	problems = append(problems, err)
	swatch, err := c.swatch.state(probe, name)
	problems = append(problems, err)
	cell = withSwatch(cell, swatch)
	selectColumn.WithoutOptimistic = optimistic
	if c.relationship != nil {
		if len(c.choices) > 0 || c.disabledOptions != nil {
			problems = append(problems, fmt.Errorf("the %s column chooses related records: remove Options, EnumOptions and DisabledOptionsFunc", name))
		}
		editable.Relationship, err = c.relationship(probe, shown.field)
		problems = append(problems, err)
		if err == nil {
			selectColumn.Relationship = &schema.Relationship{TitleAttribute: editable.Relationship.Title}
		}
	}

	return bound{base: &selectColumn.ColumnBase, label: c.shownLabel(), source: shown, cell: cell, editable: &editable, builtin: schema.BuiltinColumn{SelectColumn: selectColumn}, options: c.choiceKeys}, errors.Join(problems...)
}

type cellState = func(ctx context.Context, record any) (*schema.CellState, error)

func withSwatch(cell, swatch cellState) cellState {
	if swatch == nil {
		return cell
	}
	if cell == nil {
		return swatch
	}

	return func(ctx context.Context, record any) (*schema.CellState, error) {
		state, err := cell(ctx, record)
		if err != nil {
			return nil, err
		}
		color, err := swatch(ctx, record)
		if err != nil {
			return nil, err
		}
		if state != nil && color != nil {
			state.Color = color.Color
		}
		if state == nil {
			return color, nil
		}

		return state, nil
	}
}

// TextInputColumn is a single-line input in each row that writes the
// record's column as the input is left or Enter is pressed, under the form
// field's rules. A number column asks for a number:
//
//	table.NewTextInputColumn(&p.ReadingTime).Suffix("min")
type TextInputColumn struct {
	column[*TextInputColumn]
	editable[*TextInputColumn]

	email                       bool
	inputMode                   schema.InputMode
	step                        float64
	placeholder, prefix, suffix string
	prefixIcon, suffixIcon      schema.Icon
	prefixColor, suffixColor    schema.Color
	summaries                   []summary
}

// NewTextInputColumn returns an input that writes field's column: text, a
// number, a UUID or a netip.Addr. A pointer column takes null for an empty
// input.
func NewTextInputColumn[V any](field *V) *TextInputColumn {
	c := &TextInputColumn{}
	c.column = newColumn(c, field)
	c.editable = editable[*TextInputColumn]{self: c}

	return c
}

// Email asks for an email address, which the browser checks, on a text
// column.
func (c *TextInputColumn) Email() *TextInputColumn {
	c.email = true

	return c
}

// InputMode sets the keyboard that the browser shows.
func (c *TextInputColumn) InputMode(mode schema.InputMode) *TextInputColumn {
	c.inputMode = mode

	return c
}

// Step sets the interval that a number input's arrows step by.
func (c *TextInputColumn) Step(step float64) *TextInputColumn {
	c.step = step

	return c
}

// Placeholder sets the text shown while the input is empty.
func (c *TextInputColumn) Placeholder[T i18n.Words](placeholder T) *TextInputColumn {
	var key *i18n.Label
	c.placeholder, key = messages.WordsOf(placeholder)
	c.texts.set("placeholder", key)

	return c
}

// Prefix shows text before the input, such as a currency's sign.
func (c *TextInputColumn) Prefix[T i18n.Words](prefix T) *TextInputColumn {
	var key *i18n.Label
	c.prefix, key = messages.WordsOf(prefix)
	c.texts.set("prefix", key)

	return c
}

// Suffix shows text after the input, such as a unit.
func (c *TextInputColumn) Suffix[T i18n.Words](suffix T) *TextInputColumn {
	var key *i18n.Label
	c.suffix, key = messages.WordsOf(suffix)
	c.texts.set("suffix", key)

	return c
}

// PrefixIcon shows an icon before the input, after the prefix.
func (c *TextInputColumn) PrefixIcon(icon schema.Icon) *TextInputColumn {
	c.prefixIcon = icon

	return c
}

// SuffixIcon shows an icon after the input, before the suffix.
func (c *TextInputColumn) SuffixIcon(icon schema.Icon) *TextInputColumn {
	c.suffixIcon = icon

	return c
}

// PrefixIconColor colors the prefix icon.
func (c *TextInputColumn) PrefixIconColor(color schema.Color) *TextInputColumn {
	c.prefixColor = color

	return c
}

// SuffixIconColor colors the suffix icon.
func (c *TextInputColumn) SuffixIconColor(color schema.Color) *TextInputColumn {
	c.suffixColor = color

	return c
}

func (c *TextInputColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolveEditable(probe)
	if err != nil {
		return bound{}, err
	}
	name := shown.field.Column
	var problems []error
	value := shown.field.Type
	nullable := value.Kind() == reflect.Pointer
	if nullable {
		value = value.Elem()
	}
	decimal := value == reflect.TypeFor[numeric.Decimal]()
	number := decimal || isScalarKind(value.Kind()) && value.Kind() != reflect.String && value.Kind() != reflect.Bool
	address := value == reflect.TypeFor[netip.Addr]() || value == reflect.TypeFor[uuid.UUID]()
	if !number && !address && value.Kind() != reflect.String {
		problems = append(problems, fmt.Errorf("the %s input column writes text, a number, a UUID or an IP address, which its column, whose type is %s, doesn't hold", name, shown.field.Type))
	}
	if c.email && number {
		problems = append(problems, fmt.Errorf("the %s input column holds a number, which Email doesn't apply to", name))
	}
	if c.email && address {
		problems = append(problems, fmt.Errorf("the %s input column holds a %s, which Email doesn't apply to", name, value))
	}
	if c.step != 0 && !number {
		problems = append(problems, fmt.Errorf("the %s input column holds text, which Step doesn't apply to", name))
	}
	if c.searchable && number {
		problems = append(problems, fmt.Errorf("the %s input column holds a number, which the search, matching text with LIKE, can't look in: leave Searchable off", name))
	}
	if c.searchable && address {
		problems = append(problems, fmt.Errorf("the %s input column holds a %s, which the search, matching text with LIKE, can't look in: leave Searchable off", name, value))
	}
	input := &schema.TextInputColumn{
		ColumnBase: base, InputMode: c.inputMode,
		PrefixIcon: c.prefixIcon, PrefixIconColor: c.prefixColor, SuffixIcon: c.suffixIcon, SuffixIconColor: c.suffixColor,
	}
	switch {
	// A decimal travels as text, so that its digits reach the server exactly.
	case decimal:
		input.InputMode = cmp.Or(c.inputMode, schema.InputModeDecimal)
	case number:
		input.Type = schema.TextInputTypeNumber
	case c.email:
		input.Type = schema.TextInputTypeEmail
	}
	if nullable {
		input.Nullable = new(true)
	}
	if c.step != 0 {
		input.Step = new(c.step)
	}
	for text, set := range map[**string]string{&input.Placeholder: c.placeholder, &input.Prefix: c.prefix, &input.Suffix: c.suffix} {
		if set != "" {
			*text = new(set)
		}
	}
	editable, cell, optimistic, err := c.bindEditable(probe, name, bind.Editable{})
	problems = append(problems, err)
	input.WithoutOptimistic = optimistic
	summarizers, summaries, err := bindSummaries(shown.field, c.kind, c.summaries)
	problems = append(problems, err)
	input.Summarizers = summarizers

	return bound{base: &input.ColumnBase, label: c.shownLabel(), source: shown, cell: cell, editable: &editable, summaries: summaries, builtin: schema.BuiltinColumn{TextInputColumn: input}}, errors.Join(problems...)
}

func (c *column[Self]) resolveEditable(probe *bind.Probe) (source, schema.ColumnBase, error) {
	if c.kind != kindField {
		return source{}, schema.ColumnBase{}, errors.New("an editable column writes a column of the record: give it a field of the probe")
	}

	return c.resolve(probe)
}

func checkBoolean(field bind.Field) error {
	value := field.Type
	if value.Kind() == reflect.Pointer {
		value = value.Elem()
	}
	if value.Kind() != reflect.Bool {
		return fmt.Errorf("the %s column switches a bool, which its column, whose type is %s, isn't", field.Column, field.Type)
	}

	return nil
}

func isScalarKind(kind reflect.Kind) bool {
	switch kind {
	case reflect.String, reflect.Bool,
		reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64,
		reflect.Float32, reflect.Float64:
		return true
	}

	return false
}
