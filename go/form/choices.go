package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strconv"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// As Filament's maxItemsForProcessing.
const maxItemsForProcessing = 500

type choices struct {
	options    []schema.SelectOption
	optionKeys messages.Labels
	// fixed is whether Options or EnumOptions gave the options, which a
	// query may leave empty.
	fixed         bool
	boolean       bool
	disabledFunc  func(ctx context.Context, value string) bool
	columns       *schema.Responsive[int]
	gridDirection schema.GridDirection
	dependentOptions
}

// dependentOptions are options that OptionsFunc finds from the values of other
// fields of the form.
type dependentOptions struct {
	optionsFunc func(ctx context.Context, parents []string) ([]schema.SelectOption, error)
	optionsFrom []any
}

func (d dependentOptions) parents(probe *bind.Probe) (*schema.OptionsFrom, error) {
	if len(d.optionsFrom) == 0 {
		return nil, errors.New("OptionsFunc names no field that the options depend on")
	}
	from := &schema.OptionsFrom{}
	for _, ptr := range d.optionsFrom {
		column, err := probe.ResolveRead(ptr)
		if err != nil {
			return nil, err
		}
		from.Fields = append(from.Fields, column.Column)
	}

	return from, nil
}

func (d dependentOptions) find(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
	// A parent that the request leaves out has no value yet, and a parent
	// without a value offers no options.
	values := make([]string, len(d.optionsFrom))
	copy(values, query.Parents)
	if slices.Contains(values, "") {
		return nil, nil
	}

	return d.optionsFunc(ctx, values)
}

// follow makes the field's input find its options with OptionsFunc, and
// returns the fields that they depend on, if it is set.
func (c *choices) follow(probe *bind.Probe, column string, input *bind.Input) (*schema.OptionsFrom, error) {
	if c.optionsFunc == nil {
		return nil, nil
	}
	if c.fixed || c.boolean || c.disabledFunc != nil {
		return nil, fmt.Errorf("the %s field finds its options with OptionsFunc, which takes no others and disables none: drop the other setters of options", column)
	}
	from, err := c.parents(probe)
	if err != nil {
		return nil, fmt.Errorf("the %s field: %w", column, err)
	}
	input.Options, input.Parents = c.find, from.Fields

	return from, nil
}

// enumOption returns value's option, which writes its text and shows its
// label, and keeps the labels in keys for each request to read in its
// locale.
func enumOption[E i18n.Labeled[T], T i18n.Words](value E, keys *messages.Labels) schema.SelectOption {
	return keys.Option(fmt.Sprint(value), i18n.LabelOf(value.Label()))
}

// byOption returns what of gives each of values, by the option that holds it.
func byOption[E comparable, V any](values []E, of func(E) V) map[string]V {
	all := make(map[string]V, len(values))
	for _, value := range values {
		all[fmt.Sprint(value)] = of(value)
	}

	return all
}

func (c *choices) optionLabels() messages.Labels {
	return c.optionKeys
}

// A boolean field has "true" and "false" without options.
func (c *choices) values() []string {
	if c.boolean && !c.fixed {
		return []string{"true", "false"}
	}
	values := make([]string, len(c.options))
	for i, option := range c.options {
		values[i] = option.Value
	}

	return values
}

// A disabling is the options that a DisabledOptionsFunc shows without
// letting a request's user choose them, among those of values.
type disabling struct {
	values   []string
	disabled func(ctx context.Context, value string) bool
}

func (d disabling) in(ctx context.Context) []string {
	return slices.DeleteFunc(slices.Clone(d.values), func(value string) bool { return !d.disabled(ctx, value) })
}

// props returns own with the options that the request disables beside its
// props.
func (d disabling) props(own func(ctx context.Context) (map[string]any, error)) func(ctx context.Context) (map[string]any, error) {
	if d.disabled == nil {
		return own
	}

	return func(ctx context.Context) (map[string]any, error) {
		props := map[string]any{}
		if own != nil {
			var err error
			if props, err = own(ctx); err != nil {
				return nil, err
			}
		}
		if disabled := d.in(ctx); len(disabled) > 0 {
			props["disabledOptions"] = disabled
		}

		return props, nil
	}
}

// Validate checks the field's value against the options that ctx's user may
// choose, and what the record holds, as listIn does.
func (d disabling) Validate(ctx context.Context, field validation.Field) error {
	disabled := d.in(ctx)

	return in(slices.DeleteFunc(slices.Clone(d.values), func(value string) bool { return slices.Contains(disabled, value) })...).Validate(ctx, field)
}

// Implicit runs the rule on a text of spaces, as listIn does.
func (disabling) Implicit() bool { return true }

func (c *choices) check(column string, t reflect.Type, keyed map[string]map[string]bool) []error {
	var problems []error
	seen := map[string]bool{}
	for _, option := range c.options {
		if seen[option.Value] {
			problems = append(problems, fmt.Errorf("the %s field has two options with the value %q", column, option.Value))
		}
		seen[option.Value] = true
		if !holds(t, option.Value) {
			problems = append(problems, fmt.Errorf("the option %q of the %s field isn't a value of its column, of type %s", option.Value, column, t))
		}
	}
	values := c.values()
	for _, what := range slices.Sorted(maps.Keys(keyed)) {
		for _, value := range slices.Sorted(maps.Keys(keyed[what])) {
			if !slices.Contains(values, value) {
				problems = append(problems, fmt.Errorf("the %s field's %s for %q matches none of its options", column, what, value))
			}
		}
	}

	return problems
}

// defaultProblem reports a fixed default, the JSON start, that chooses something other than values, which no create could
// save.
func defaultProblem(column string, start jsontext.Value, values []string) error {
	if start == nil || start.Kind() == 'n' {
		return nil
	}
	items := []jsontext.Value{start}
	if start.Kind() == '[' {
		if err := json.Unmarshal(start, &items); err != nil {
			return err
		}
	}
	for _, item := range items {
		text := item.String()
		if item.Kind() == '"' {
			if err := json.Unmarshal(item, &text); err != nil {
				return err
			}
		}
		if !slices.Contains(values, text) {
			return fmt.Errorf("the %s field starts with %q, which is none of the options that it can choose: add the option, or start with another", column, text)
		}
	}

	return nil
}

func (c *choices) rule() validation.Rule {
	if c.disabledFunc == nil {
		return in(c.values()...)
	}

	return disabling{c.values(), c.disabledFunc}
}

func (c *choices) booleanRules() []validation.Rule {
	if c.disabledFunc == nil {
		return []validation.Rule{sentBoolean}
	}

	return []validation.Rule{sentBoolean, c.rule()}
}

// Laravel Go's rule.In refuses an empty list, which Laravel's in rule passes.
func in(values ...string) validation.Rule {
	return listIn(values)
}

type listIn []string

// Validate passes no choice, which is null or an empty list, and checks any
// other value with In. An edit keeps what its record holds, whether its
// option is disabled or gone.
func (l listIn) Validate(ctx context.Context, field validation.Field) error {
	value := reflect.ValueOf(field.Value)
	if !value.IsValid() || (value.Kind() == reflect.Slice || value.Kind() == reflect.Map) && value.Len() == 0 {
		return nil
	}
	values := slices.Concat([]string(l), validate.Kept(ctx, field.Path))
	// In refuses an empty text whatever its values are.
	if field.Value == "" && slices.Contains(values, "") {
		return nil
	}

	return rule.In(values...).Validate(ctx, field)
}

// Implicit runs the rule on a text of spaces, which Laravel skips as blank.
func (listIn) Implicit() bool {
	return true
}

// An empty text chooses nothing, unless an option has it for its value: the field reads it as null, which only a
// nullable column holds.
func withoutEmptyChoice(input *bind.Input, column reflect.Type, options []string) {
	if bind.IsList(column) || slices.Contains(options, "") {
		return
	}
	input.Clean = func(_ context.Context, value any) any {
		if value == "" {
			return nil
		}
		return value
	}
}

func holds(t reflect.Type, value string) bool {
	t = valueType(t)
	if inner, ok := bind.JSONValue(t); ok {
		t = inner
	}
	if t.Kind() == reflect.Slice || t.Kind() == reflect.Array {
		t = valueType(t.Elem())
	}
	target := reflect.New(t).Interface()
	switch t.Kind() {
	case reflect.Bool:
		_, err := strconv.ParseBool(value)
		return err == nil
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64,
		reflect.Float32, reflect.Float64:
		return json.Unmarshal([]byte(value), target) == nil
	}
	quoted, err := json.Marshal(value)

	return err == nil && json.Unmarshal(quoted, target) == nil
}

func columnsOf(columns int) *schema.Responsive[int] {
	return new(grid.Columns(columns))
}

// The rules must see a list or a map rather than its db.JSON, which the dehydration wraps back.
func unwrapped(t reflect.Type) (reflect.Type, func(wire, column reflect.Value) error) {
	inner, ok := bind.JSONValue(valueType(t))
	if !ok {
		return nil, nil
	}
	wire := inner
	if isNullable(t) {
		wire = reflect.PointerTo(inner)
	}

	return wire, func(value, column reflect.Value) error {
		if column.Kind() == reflect.Pointer {
			if value.IsNil() {
				column.SetZero()
				return nil
			}
			column.Set(reflect.New(column.Type().Elem()))
			column.Elem().FieldByName("V").Set(value.Elem())
			return nil
		}
		column.FieldByName("V").Set(value)
		return nil
	}
}

// The panel checks it before any other rule reads the items.
type itemsCap struct {
	max int
}

// Validate fails on a list of more than max items.
func (c itemsCap) Validate(ctx context.Context, field validation.Field) error {
	value := reflect.ValueOf(field.Value)
	if value.Kind() == reflect.Pointer {
		value = value.Elem()
	}
	if (value.Kind() == reflect.Slice || value.Kind() == reflect.Map) && value.Len() > c.max {
		return &validation.Failure{
			Rule:    "max_items_for_processing",
			Message: messages.Message(ctx, "validation.too_many_items"),
			Replace: map[string]string{"max": strconv.Itoa(c.max)},
		}
	}

	return nil
}

// optionTexts are texts of options by value, such as the lines under their
// labels, which each request reads in its language, in the prop that names
// them.
type optionTexts struct {
	prop  string
	words map[string]string
	keys  messages.Labels
}

func optionTextsOf[T i18n.Words](prop string, given map[string]T) optionTexts {
	texts := optionTexts{prop: prop, words: make(map[string]string, len(given))}
	for value, text := range given {
		texts.words[value] = texts.keys.Add(value, i18n.LabelOf(text))
	}

	return texts
}

// in returns the texts in the locale of ctx.
func (o optionTexts) in(ctx context.Context) map[string]string {
	words := maps.Clone(o.words)
	maps.Copy(words, o.keys.In(ctx))

	return words
}

// requestOwnProps returns the texts in the request's language.
func (o optionTexts) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	if len(o.keys) == 0 {
		return nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		return map[string]any{o.prop: o.in(ctx)}, nil
	}
}
