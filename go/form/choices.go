package form

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// maxItemsForProcessing is how many items a list field takes by default
// before the panel refuses it unread, as Filament's maxItemsForProcessing.
const maxItemsForProcessing = 500

// choices is what the fields that choose among fixed options share: the
// options, those that a function disables, and the grid they sit in.
type choices struct {
	options       []schema.SelectOption
	boolean       bool
	disabledFunc  func(value string) bool
	columns       *schema.Responsive[int]
	gridDirection schema.GridDirection
}

// values returns the options' values: "true" and "false" for a boolean
// field without options.
func (c *choices) values() []string {
	if c.boolean && len(c.options) == 0 {
		return []string{"true", "false"}
	}
	values := make([]string, len(c.options))
	for i, option := range c.options {
		values[i] = option.Value
	}

	return values
}

// disabledValues returns the values of the options that the function disables.
func (c *choices) disabledValues() []string {
	if c.disabledFunc == nil {
		return nil
	}

	return slices.DeleteFunc(c.values(), func(value string) bool { return !c.disabledFunc(value) })
}

// check returns the problems of the options of the field of column, a
// field of type t: options that its column can't hold or that repeat, and
// keys of keyed that aren't the value of an option, each named by what.
func (c *choices) check(column string, t reflect.Type, keyed map[string]map[string]bool) []error {
	var problems []error
	seen := map[string]bool{}
	for _, option := range c.options {
		if seen[option.Value] {
			problems = append(problems, fmt.Errorf("the %s field has two options with the value %q", column, option.Value))
		}
		seen[option.Value] = true
		if !holds(t, option.Value) {
			problems = append(problems, fmt.Errorf("the option %q of the %s field isn't a value of its column, a %s", option.Value, column, t))
		}
	}
	values := c.values()
	for _, what := range slices.Sorted(maps.Keys(keyed)) {
		for _, value := range slices.Sorted(maps.Keys(keyed[what])) {
			if !slices.Contains(values, value) {
				problems = append(problems, fmt.Errorf("a %s of the %s field is for %q, which isn't one of its options", what, column, value))
			}
		}
	}

	return problems
}

// rule returns the shared rule of the options: the value is one of the
// options that aren't disabled, or for a list, each of its items is.
func (c *choices) rule() validation.Rule {
	disabled := c.disabledValues()

	return in(slices.DeleteFunc(c.values(), func(value string) bool { return slices.Contains(disabled, value) })...)
}

// in is the rule that a value is one of values, or for a list, that each of
// its items is, so an empty list passes as Laravel's in rule passes it:
// Laravel for Go's rule.In refuses an empty list.
func in(values ...string) validation.Rule {
	return listIn{in: rule.In(values...)}
}

type listIn struct {
	in validation.Rule
}

// Validate passes an empty list, and checks any other value with In.
func (l listIn) Validate(ctx context.Context, field validation.Field) error {
	value := reflect.ValueOf(field.Value)
	if (value.Kind() == reflect.Slice || value.Kind() == reflect.Map) && value.Len() == 0 {
		return nil
	}

	return l.in.Validate(ctx, field)
}

// holds reports whether a column of type t, or of its items for a list,
// holds value as the browser sends an option's.
func holds(t reflect.Type, value string) bool {
	t = valueType(t)
	if inner, ok := jsonInner(t); ok {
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

// columnsOf returns the grid of a bare count of columns, as a form's.
func columnsOf(columns int) *schema.Responsive[int] {
	return new(grid.Columns(columns))
}

// isList reports whether a column of type t holds a list: a slice, an
// array, or Laravel for Go's db.JSON over one.
func isList(t reflect.Type) bool {
	t = valueType(t)
	if inner, ok := jsonInner(t); ok {
		t = inner
	}

	return t.Kind() == reflect.Slice || t.Kind() == reflect.Array
}

// jsonInner returns the type that t, Laravel for Go's db.JSON over a Go
// type, wraps.
func jsonInner(t reflect.Type) (reflect.Type, bool) {
	if t.Kind() != reflect.Struct || t.PkgPath() != "go.laravel.com/db" || !strings.HasPrefix(t.Name(), "JSON[") {
		return nil, false
	}
	value, ok := t.FieldByName("V")
	if !ok {
		return nil, false
	}

	return value.Type, true
}

// unwrapped returns the type that a request's value for a column of type t
// binds to, the value itself rather than its db.JSON, so that the rules see
// a list or a map, and the dehydration that wraps it back. A column of any
// other type binds as it is.
func unwrapped(t reflect.Type) (reflect.Type, func(wire, column reflect.Value) error) {
	inner, ok := jsonInner(valueType(t))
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

// itemsCap is the rule that a list holds at most max items, which the
// panel checks before any other rule reads them.
type itemsCap struct {
	max int
}

// Validate fails on a list of more than max items.
func (c itemsCap) Validate(_ context.Context, field validation.Field) error {
	value := reflect.ValueOf(field.Value)
	if value.Kind() == reflect.Pointer {
		value = value.Elem()
	}
	if (value.Kind() == reflect.Slice || value.Kind() == reflect.Map) && value.Len() > c.max {
		return &validation.Failure{
			Rule:    "max_items_for_processing",
			Message: "The :attribute field has more than :max items.",
			Replace: map[string]string{"max": strconv.Itoa(c.max)},
		}
	}

	return nil
}
