package table

import (
	"errors"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Tab is a tab above a table, which ?tab= chooses, and which keeps the list
// to the records that its filters keep.
type Tab struct {
	name       string
	label      string
	icon       schema.Icon
	badgeCount bool
	badgeColor schema.Color
	filters    []tabFilter
	problems   []error
}

// tabFilter keeps a tab's records to those whose column equals a value.
type tabFilter struct {
	ptr   any
	value any
}

// NewTab returns a tab named name, its key in ?tab=, labelled from the name
// unless Label sets another:
//
//	table.NewTab("drafts").Filter(&p.Status, "draft").BadgeCount()
func NewTab(name string) *Tab {
	t := &Tab{name: name, label: halogen.Headline(name)}
	if !halogen.IsKebab(name) {
		t.problems = append(t.problems, fmt.Errorf("the tab %q isn't named in kebab-case, as ?tab= takes it", name))
	}

	return t
}

// Label sets the tab's label.
func (t *Tab) Label(label string) *Tab {
	t.label = label

	return t
}

// Icon shows an icon before the tab's label.
func (t *Tab) Icon(icon schema.Icon) *Tab {
	t.icon = icon

	return t
}

// BadgeCount shows how many records the tab keeps beside its label.
func (t *Tab) BadgeCount() *Tab {
	t.badgeCount = true

	return t
}

// BadgeColor sets the color of the count's badge.
func (t *Tab) BadgeColor(color schema.Color) *Tab {
	t.badgeColor = color

	return t
}

// Filter keeps the tab's records to those whose column of field, a pointer
// to a field of the probe, equals value. Each call keeps them to one more.
func (t *Tab) Filter(field any, value any) *Tab {
	t.filters = append(t.filters, tabFilter{ptr: field, value: value})

	return t
}

func (t *Tab) bind(probe *bind.Probe) (schema.TableTab, bind.Tab, error) {
	problems := t.problems
	tab := bind.Tab{Name: t.name}
	for _, filter := range t.filters {
		field, err := probe.Resolve(filter.ptr)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s tab's filter: %w", t.name, err))
			continue
		}
		tab.Constraints = append(tab.Constraints, bind.Constraint{Column: field.Column, Op: bind.ConstraintEq, Values: []any{filter.value}})
	}
	tableTab := schema.TableTab{Name: t.name, Label: t.label, Icon: t.icon, BadgeColor: t.badgeColor}
	if t.badgeCount {
		tableTab.BadgeCount = new(true)
	}

	return tableTab, tab, errors.Join(problems...)
}
