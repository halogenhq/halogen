package table

import (
	"context"
	"errors"
	"fmt"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// Tab is a tab above a table, which ?tab= chooses, and which keeps the list
// to the records that its filters keep.
type Tab struct {
	site        callsite.Site
	name        string
	label       string
	labelKey    *i18n.Label
	icon        schema.Icon
	badgeCount  bool
	badgeColor  schema.Color
	constraints []tabConstraint
	narrowed    bind.Narrowed
	visibleFor  *bind.Ability
	problems    []error
}

type tabConstraint struct {
	ptr any
	is  Is
}

// Is is what a tab's Constraint keeps of a column's values, such as
// table.IsNull().
type Is struct {
	op     bind.ConstraintOp
	values []any
}

// IsNull keeps the records whose column holds no value.
func IsNull() Is { return Is{op: bind.ConstraintNull} }

// IsNotNull keeps the records whose column holds a value.
func IsNotNull() Is { return Is{op: bind.ConstraintNotNull} }

// IsAbove keeps the records whose column holds a value greater than value.
func IsAbove(value any) Is { return Is{op: bind.ConstraintGt, values: []any{value}} }

// IsAtLeast keeps the records whose column holds value or a greater one.
func IsAtLeast(value any) Is { return Is{op: bind.ConstraintGe, values: []any{value}} }

// IsBelow keeps the records whose column holds a value less than value.
func IsBelow(value any) Is { return Is{op: bind.ConstraintLt, values: []any{value}} }

// IsAtMost keeps the records whose column holds value or a less one.
func IsAtMost(value any) Is { return Is{op: bind.ConstraintLe, values: []any{value}} }

// IsOneOf keeps the records whose column holds one of values.
func IsOneOf(values ...any) Is { return Is{op: bind.ConstraintIn, values: values} }

// NewTab returns a tab named name, its value in ?tab=, labelled from the
// name unless Label sets another, "Needs review" for needs_review:
//
//	table.NewTab("drafts").Filter(&p.Status, "draft").BadgeCount()
func NewTab(name string) *Tab {
	t := &Tab{site: callsite.Here(), name: name, label: bind.Field{Column: name}.Label()}
	if name == "" {
		t.problems = append(t.problems, errors.New("a tab has no name, its value in ?tab="))
	}

	return t
}

// Label sets the tab's label.
func (t *Tab) Label[T i18n.Words](label T) *Tab {
	t.label, t.labelKey = messages.WordsOf(label)

	return t
}

// Icon shows an icon before the tab's label.
func (t *Tab) Icon(icon schema.Icon) *Tab {
	t.icon = icon

	return t
}

// BadgeCount shows how many records the tab keeps beside its label, which
// the list counts after the page loads, every counted tab in one query.
func (t *Tab) BadgeCount() *Tab {
	t.badgeCount = true

	return t
}

// BadgeColor sets the color of the count's badge, gray without one.
func (t *Tab) BadgeColor(color schema.Color) *Tab {
	t.badgeColor = color

	return t
}

// Filter keeps the tab's records to those whose column of field, a pointer
// to a field of the probe, equals value, or is null for nil. Each call
// keeps them to one more.
func (t *Tab) Filter[V any](field *V, value any) *Tab {
	is := Is{op: bind.ConstraintEq, values: []any{value}}
	if value == nil {
		is = IsNull()
	}
	t.constraints = append(t.constraints, tabConstraint{ptr: field, is: is})

	return t
}

// Constraint keeps the tab's records to those whose column of field, a
// pointer to a field of the probe, is as is says:
//
//	tab.Constraint(&p.ReviewerID, table.IsNull())
//
// Each call keeps them to one more.
func (t *Tab) Constraint[V any](field *V, is Is) *Tab {
	t.constraints = append(t.constraints, tabConstraint{ptr: field, is: is})

	return t
}

// Scope keeps the tab's records to those that scope keeps, a function over
// the list's query that the model may declare:
//
//	table.NewTab("published").Scope(models.Published)
//
// The resource checks M against its own model when the panel registers.
func (t *Tab) Scope[M any](scope func(query *model.Builder[M]) *model.Builder[M]) *Tab {
	t.narrowed.Scope = bind.ScopeOf(scope)

	return t
}

// QueryFunc keeps the tab's records to those of the query that narrow
// returns from the list's query for the request on ctx and its user:
//
//	tab.QueryFunc(func(ctx context.Context, query *model.Builder[models.Post], user *models.User) (*model.Builder[models.Post], error) {
//		return query.WhereEq("author_id", user.ID), nil
//	})
//
// The tab keeps no record for a guest. The resource checks M and U against
// its own when the panel registers.
func (t *Tab) QueryFunc[M any, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U) (*model.Builder[M], error)) *Tab {
	t.narrowed.Query = bind.QueryOf(narrow)

	return t
}

// VisibleFor shows the tab only to the users whom ability allows, a policy's
// function without a record, which the panel asks on each request:
//
//	table.NewTab("unpaid").Filter(&o.Status, "unpaid").VisibleFor(policies.ViewFinances)
//
// Any other user's ?tab= of it opens the list as it opens without one. It
// tidies the list: the policy and QueryFunc guard the records.
func (t *Tab) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *Tab {
	t.visibleFor = bind.AbilityOf(ability)

	return t
}

func (t *Tab) declaredAt() callsite.Site { return t.site }

func (t *Tab) bind(probe *bind.Probe) (schema.TableTab, bind.Tab, error) {
	problems := append(slices.Clone(t.problems), t.narrowed.Problem("the "+t.name+" tab's"), t.visibleFor.Problem("the "+t.name+" tab's VisibleFor"))
	tab := bind.Tab{Name: t.name, BadgeCount: t.badgeCount, VisibleFor: t.visibleFor, Callbacks: t.narrowed.Callbacks()}
	for _, constraint := range t.constraints {
		field, err := probe.Resolve(constraint.ptr)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s tab's constraint: %w", t.name, err))
			continue
		}
		tab.Constraints = append(tab.Constraints, bind.Constraint{Column: field.Column, Op: constraint.is.op, Values: constraint.is.values})
	}
	if t.narrowed.IsSet() {
		tab.Constraints = append(tab.Constraints, bind.Constraint{Op: bind.ConstraintScope, Scope: t.narrowed.Apply})
	}
	tableTab := schema.TableTab{Name: t.name, Label: t.label, Icon: t.icon, BadgeColor: t.badgeColor}
	if t.badgeCount {
		tableTab.BadgeCount = new(true)
	}

	return tableTab, tab, errors.Join(problems...)
}
