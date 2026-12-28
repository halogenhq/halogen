package bind

import (
	"errors"
	"fmt"
	"slices"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Outer is what a name starts with when it is a field's of the form around
// the item that reads it, once for each form further out.
const Outer = "../"

// Within makes p the probe of the items that outer's field list holds, so
// that what reads the live values of an item's form may read those of the
// form around it too.
func (p *Probe) Within(outer *Probe, list string) *Probe {
	p.outer, p.list = outer, list

	return p
}

// ResolveRead resolves ptr as Resolve does, for a condition or the options of
// a select, which may read a field of a form around the item's: its column
// then starts with "../", once for each form out.
func (p *Probe) ResolveRead(ptr any) (Field, error) {
	field, err := p.Resolve(ptr)
	if err == nil || p.Holds(ptr) {
		return field, err
	}
	prefix, list := Outer, p.list
	for outer := p.outer; outer != nil; outer = outer.outer {
		found, failed := outer.Resolve(ptr)
		if failed != nil && outer.Holds(ptr) {
			return Field{}, failed
		}
		if failed == nil {
			if found.Column == list {
				return Field{}, fmt.Errorf("reads the %s field of the form around it, which holds the item itself", list)
			}
			outer.readByItems = append(outer.readByItems, found.Column)
			found.Column = prefix + found.Column
			return found, nil
		}
		prefix, list = prefix+Outer, outer.list
	}

	return Field{}, err
}

// UnreadableByItems returns a problem for each column that an item read of the
// form that bound over the probe, of inputs, and that no field of it holds.
func (p *Probe) UnreadableByItems(inputs []Input) error {
	var problems []error
	slices.Sort(p.readByItems)
	for _, column := range slices.Compact(p.readByItems) {
		if !slices.ContainsFunc(inputs, func(input Input) bool { return input.Field.Column == column }) {
			problems = append(problems, fmt.Errorf("an item reads %s's %s column of the form around it, which has no such field: add one, such as a hidden field", p.Model(), column))
		}
	}
	p.readByItems = nil

	return errors.Join(problems...)
}

// Around returns what the items of the lists among inputs read of values, the
// form's values as its conditions read them, once states settled which of
// them it submits: by the names that the items read them with.
func Around(inputs []Input, values map[string]any, states States) map[string]any {
	var around map[string]any
	for name := range readAround(inputs) {
		if around == nil {
			around = map[string]any{}
		}
		around[Outer+name] = nil
		if !states.IsExcluded(name) {
			around[Outer+name] = values[name]
		}
	}

	return around
}

// ReadsAround reports whether the items that input holds read the form around
// them.
func ReadsAround(input Input) bool {
	return len(readAround([]Input{input})) > 0
}

// The names that the items of the lists among inputs read of the form that holds the lists.
func readAround(inputs []Input) map[string]bool {
	names := map[string]bool{}
	read := func(name string) {
		if outer, ok := strings.CutPrefix(name, Outer); ok {
			names[outer] = true
		}
	}
	for _, list := range inputs {
		if list.Items == nil {
			continue
		}
		for _, kind := range list.Items.Kinds {
			for _, field := range kind.Inputs {
				for _, parent := range field.Parents {
					read(parent)
				}
				for _, expr := range []*schema.Expr{field.Conditions.VisibleWhen, field.Conditions.HiddenWhen, field.Conditions.RequiredWhen, field.Conditions.DisabledWhen} {
					for _, name := range FieldsRead(expr) {
						read(name)
					}
				}
			}
			for name := range readAround(kind.Inputs) {
				read(name)
			}
		}
	}

	return names
}

// FieldsRead returns the names that expr reads, none for nil.
func FieldsRead(expr *schema.Expr) []string {
	if expr == nil {
		return nil
	}
	var names []string
	if expr.Field != nil {
		names = append(names, *expr.Field)
	}
	if expr.Than != nil && expr.Than.Field != nil {
		names = append(names, *expr.Than.Field)
	}
	for i := range expr.Exprs {
		names = append(names, FieldsRead(&expr.Exprs[i])...)
	}

	return append(names, FieldsRead(expr.Expr)...)
}
