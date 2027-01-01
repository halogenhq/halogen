package bind

import (
	"maps"
	"slices"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Conditions are a field's expressions over the form's values, which the
// browser evaluates as the user edits the form and the server evaluates
// again on the submitted values.
type Conditions struct {
	VisibleWhen  *schema.Expr
	HiddenWhen   *schema.Expr
	RequiredWhen *schema.Expr
	DisabledWhen *schema.Expr
	// DehydratedWhenHidden is whether the field keeps its value while a
	// condition hides it: the form submits it, and the server validates and
	// writes it.
	DehydratedWhenHidden bool
}

func (c Conditions) isSet() bool {
	return c.VisibleWhen != nil || c.HiddenWhen != nil || c.RequiredWhen != nil || c.DisabledWhen != nil
}

func (c Conditions) state(values map[string]any) (hidden, required, disabled bool) {
	hidden = (c.VisibleWhen != nil && !c.VisibleWhen.Evaluate(values)) || (c.HiddenWhen != nil && c.HiddenWhen.Evaluate(values))
	required = c.RequiredWhen != nil && c.RequiredWhen.Evaluate(values)
	disabled = c.DisabledWhen != nil && c.DisabledWhen.Evaluate(values)

	return hidden, required, disabled
}

// States are what the conditions of a form's inputs make of them over one
// submitted input: the columns that submit nothing, because the operation
// doesn't write them or an expression hides or disables them, and those
// that an expression requires.
type States struct {
	excluded map[string]bool
	required map[string]bool
	// leftOut are the columns that the write leaves out, which the conditions read.
	leftOut map[string]bool
}

// ResolveStates evaluates the conditions of inputs over values, the
// submitted input by column, on operation. A column that no input writes on
// operation, or that access locks, submits nothing, and so does one whose
// input an expression hides, unless it is dehydrated when hidden, or
// disables, which can change the other inputs' expressions, so this repeats
// until no input's state changes, as the browser does before it submits. One
// that access leaves out submits nothing either, and the conditions read it.
// Expressions that read one another in a cycle may never settle: when a
// round per input, and one more, leave some input's state still changing,
// ResolveStates returns the columns whose state the last round changed, in
// form order, and false. The values of an item hold those of [Around] too.
func ResolveStates(all []Input, values map[string]any, operation schema.Operation, access Access) (States, []string, bool) {
	inputs := slices.DeleteFunc(slices.Clone(all), func(input Input) bool { return !input.Writes(operation) })
	locked := map[string]bool{}
	for _, input := range all {
		if !slices.ContainsFunc(inputs, func(writes Input) bool { return writes.Field.Column == input.Field.Column }) ||
			access.IsLocked(input.Field.Column) && !access.leftOut[input.Field.Column] {
			locked[input.Field.Column] = true
		}
	}
	states := States{excluded: maps.Clone(locked), required: map[string]bool{}, leftOut: access.leftOut}
	if !slices.ContainsFunc(inputs, func(input Input) bool { return input.Conditions.isSet() }) {
		return states, nil, true
	}
	var changed map[string]bool
	for range len(inputs) + 1 {
		submitted := map[string]any{}
		for _, input := range inputs {
			if value, ok := values[input.Field.Column]; ok && !states.excluded[input.Field.Column] {
				submitted[input.Field.Column] = value
			}
		}
		for name, value := range values {
			if strings.HasPrefix(name, Outer) {
				submitted[name] = value
			}
		}
		excluded := maps.Clone(locked)
		states.required = map[string]bool{}
		for _, input := range inputs {
			hidden, required, disabled := input.Conditions.state(submitted)
			if (hidden && !input.Conditions.DehydratedWhenHidden) || disabled {
				excluded[input.Field.Column] = true
			}
			if required {
				states.required[input.Field.Column] = true
			}
		}
		if maps.Equal(excluded, states.excluded) {
			return states, nil, true
		}
		changed = map[string]bool{}
		for column := range excluded {
			if !states.excluded[column] {
				changed[column] = true
			}
		}
		for column := range states.excluded {
			if !excluded[column] {
				changed[column] = true
			}
		}
		states.excluded = excluded
	}
	var unsettled []string
	for _, input := range inputs {
		if changed[input.Field.Column] && !slices.Contains(unsettled, input.Field.Column) {
			unsettled = append(unsettled, input.Field.Column)
		}
	}

	return states, unsettled, false
}

// IsExcluded reports whether the input of column submits nothing, so that
// it is neither validated nor written.
func (s States) IsExcluded(column string) bool {
	return s.excluded[column] || s.leftOut[column]
}

// IsRequired reports whether the input's required-when expression holds.
func (s States) IsRequired(column string) bool {
	return s.required[column]
}
