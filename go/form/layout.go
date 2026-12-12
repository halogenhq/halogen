package form

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// visibility is where a layout or a content component shows: the pages that
// hide it, the conditions that show or hide it and the users whom its
// layouts' VisibleFor show it to, which the components that a layout holds
// take on, so that a field that its layout hides submits nothing. It
// carries what the form's components change for each request as the form
// binds.
type visibility struct {
	hiddenOn    []halogen.Operation
	visibleWhen *schema.Expr
	hiddenWhen  *schema.Expr
	visibleFor  []func(ctx context.Context) (bool, error)
	adjusting   *adjusting
	// lazy is the key of the lazy section that holds the component, and
	// infolist whether an infolist holds it rather than a form.
	lazy     string
	infolist bool
}

// within adds outer, the visibility of the layout that holds the component.
func (v visibility) within(outer visibility) visibility {
	return visibility{
		hiddenOn:    appendNew(slices.Clone(v.hiddenOn), outer.hiddenOn...),
		visibleWhen: joined(schema.ExprOpAnd, v.visibleWhen, outer.visibleWhen),
		hiddenWhen:  joined(schema.ExprOpOr, v.hiddenWhen, outer.hiddenWhen),
		visibleFor:  slices.Concat(v.visibleFor, outer.visibleFor),
		adjusting:   cmp.Or(v.adjusting, outer.adjusting),
		lazy:        cmp.Or(v.lazy, outer.lazy),
		infolist:    v.infolist || outer.infolist,
	}
}

func (v visibility) isZero() bool {
	return len(v.hiddenOn) == 0 && v.visibleWhen == nil && v.hiddenWhen == nil && len(v.visibleFor) == 0
}

func (v visibility) schema() schema.Visibility {
	return schema.Visibility{HiddenOn: v.hiddenOn, VisibleWhen: v.visibleWhen, HiddenWhen: v.hiddenWhen}
}

// joined returns the one expression of exprs, or an op of their operands,
// with an operand of op spread into its own: nil without any.
func joined(op schema.ExprOp, exprs ...*schema.Expr) *schema.Expr {
	var operands []schema.Expr
	for _, expr := range exprs {
		switch {
		case expr == nil:
		case expr.Op == op:
			operands = append(operands, expr.Exprs...)
		default:
			operands = append(operands, *expr)
		}
	}
	switch len(operands) {
	case 0:
		return nil
	case 1:
		return &operands[0]
	}

	return &schema.Expr{Op: op, Exprs: operands}
}

// bindWithin binds the field inside layouts whose visibility is outer: it is
// hidden on their pages too, and while their conditions hide them.
func (f *field[F]) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	binder, ok := any(f.self).(interface {
		bind(probe *bind.Probe) (schema.Component, []bind.Input, error)
	})
	if !ok {
		return schema.Component{}, nil, fmt.Errorf("%T can't bind its field", f.self)
	}
	component, inputs, err := binder.bind(probe)
	if err != nil {
		return component, inputs, err
	}
	if len(inputs) == 1 {
		err = f.finish(&component, &inputs[0], outer)
	}
	component, inputs, shownErr := shownWithin(component, inputs, outer)

	return component, inputs, errors.Join(err, shownErr)
}

// shownWithin hides component, with inputs, the fields that it binds, on the
// pages of outer, the visibility of the layouts that hold it, and while
// outer's conditions hide them.
func shownWithin(component schema.Component, inputs []bind.Input, outer visibility) (schema.Component, []bind.Input, error) {
	if outer.isZero() {
		return component, inputs, nil
	}
	var own visibility
	for key, into := range map[string]any{"hiddenOn": &own.hiddenOn, "visibleWhen": &own.visibleWhen, "hiddenWhen": &own.hiddenWhen} {
		if value, ok := component.Props[key]; ok {
			if err := json.Unmarshal(value, into); err != nil {
				return component, nil, err
			}
		}
	}
	shown := own.within(outer)
	if err := setProps(&component, map[string]any{"hiddenOn": shown.hiddenOn, "visibleWhen": shown.visibleWhen, "hiddenWhen": shown.hiddenWhen}); err != nil {
		return component, nil, err
	}
	for i := range inputs {
		input := &inputs[i]
		input.VisibleFor = allowedBy(append([]func(ctx context.Context) (bool, error){input.VisibleFor}, outer.visibleFor...)...)
		input.HiddenOn = appendNew(slices.Clone(input.HiddenOn), outer.hiddenOn...)
		input.Unwritten = appendNew(input.Unwritten, outer.hiddenOn...)
		input.Conditions.VisibleWhen = joined(schema.ExprOpAnd, input.Conditions.VisibleWhen, outer.visibleWhen)
		input.Conditions.HiddenWhen = joined(schema.ExprOpOr, input.Conditions.HiddenWhen, outer.hiddenWhen)
	}

	return component, inputs, nil
}

// setProps writes each of props that holds a value into component's props.
func setProps(component *schema.Component, props map[string]any) error {
	for key, value := range props {
		data, err := json.Marshal(value)
		if err != nil {
			return err
		}
		if string(data) != "null" && string(data) != "[]" {
			component.Props[key] = jsontext.Value(data)
		}
	}

	return nil
}

// bindChildren binds a layout's components inside outer, the layout's own
// visibility within its layouts', and returns their schemas and the inputs
// of their fields. what names the layout in a problem.
func bindChildren(probe *bind.Probe, outer visibility, what string, components []Component) ([]schema.Component, []bind.Input, error) {
	children := []schema.Component{}
	var inputs []bind.Input
	var problems []error
	for i, component := range components {
		child, bound, err := component.bindWithin(probe, outer)
		if err != nil {
			problems = append(problems, fmt.Errorf("%s's component %d: %w", what, i+1, err))
			continue
		}
		gate(&child, component, outer)
		// A field that fills its value on create shows on no page.
		if !slices.ContainsFunc(bound, func(input bind.Input) bool { return input.FillOnCreate != nil }) {
			children = append(children, child)
		}
		inputs = append(inputs, bound...)
	}

	return children, inputs, errors.Join(problems...)
}

// gate marks child, the bound component, with the VisibleFor of component,
// a layout, which leaves it out of the form for the users it doesn't allow.
func gate(child *schema.Component, component any, outer visibility) {
	if gated, ok := component.(interface {
		audienceCheck() func(ctx context.Context) (bool, error)
	}); ok && gated.audienceCheck() != nil {
		outer.adjusting.mark(child, bind.Adjustment{VisibleFor: gated.audienceCheck()})
	}
}

// audience is the users whom a layout's VisibleFor shows it to.
type audience struct {
	visibleFor func(ctx context.Context) (bool, error)
}

// audienceCheck returns the check of the layout's VisibleFor, or nil.
func (a *audience) audienceCheck() func(ctx context.Context) (bool, error) {
	return a.visibleFor
}

// restrict adds the layout's VisibleFor to shown, its visibility, for the
// fields that it holds.
func (a *audience) restrict(shown visibility) visibility {
	if a.visibleFor != nil {
		shown.visibleFor = append(slices.Clone(shown.visibleFor), a.visibleFor)
	}

	return shown
}

// allows returns the check of ability, a policy's function without a
// record.
func allows[U any](ability func() auth.Ability[U]) func(ctx context.Context) (bool, error) {
	return func(ctx context.Context) (bool, error) { return auth.Can(ctx, ability()) }
}

// layout is what a layout that takes a place in its parent's grid adds to
// placed: the users whom its VisibleFor shows it to.
type layout[C any] struct {
	placed[C]
	audience
}

// VisibleFor shows it, with the components it holds, only to the users whom
// ability allows, a policy's function without a record, as a field's
// VisibleFor does. For any other user the pages leave it out, and the panel
// neither validates nor writes its fields.
func (l *layout[C]) VisibleFor[U any](ability func() auth.Ability[U]) C {
	l.visibleFor = allows(ability)

	return l.self
}

func (l *layout[C]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
	shown, err := l.shown.visibility(probe, outer, what)

	return l.restrict(shown), err
}

// pane is what a step of a wizard or a tab adds to shown: the users whom its
// VisibleFor shows it to.
type pane[C any] struct {
	shown[C]
	audience
}

// VisibleFor shows it, with the components it holds, only to the users whom
// ability allows, as a layout's VisibleFor does.
func (p *pane[C]) VisibleFor[U any](ability func() auth.Ability[U]) C {
	p.visibleFor = allows(ability)

	return p.self
}

func (p *pane[C]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
	shown, err := p.shown.visibility(probe, outer, what)

	return p.restrict(shown), err
}

// shown is what every layout and content component shares: the pages and the
// conditions that hide it. A component type embeds it over itself, C, which
// each setter returns.
type shown[C any] struct {
	self        C
	hiddenOn    []halogen.Operation
	visibleWhen []*Expression
	hiddenWhen  []*Expression
}

// HiddenOn hides it, with the components it holds, on the pages of
// operations.
func (s *shown[C]) HiddenOn(operations ...halogen.Operation) C {
	s.hiddenOn = appendNew(s.hiddenOn, operations...)

	return s.self
}

// VisibleWhen shows it, with the components it holds, only while expression
// holds over the form's values. Each call adds an expression that must hold.
func (s *shown[C]) VisibleWhen(expression *Expression) C {
	s.visibleWhen = append(s.visibleWhen, expression)

	return s.self
}

// HiddenWhen hides it, with the components it holds, while expression holds
// over the form's values. Each call adds an expression that hides it.
func (s *shown[C]) HiddenWhen(expression *Expression) C {
	s.hiddenWhen = append(s.hiddenWhen, expression)

	return s.self
}

// visibility resolves the component's own visibility over probe, within
// outer.
func (s *shown[C]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
	own := visibility{hiddenOn: s.hiddenOn}
	var problems []error
	for _, condition := range []struct {
		expressions []*Expression
		op          schema.ExprOp
		into        **schema.Expr
	}{
		{s.visibleWhen, schema.ExprOpAnd, &own.visibleWhen},
		{s.hiddenWhen, schema.ExprOpOr, &own.hiddenWhen},
	} {
		var exprs []*schema.Expr
		for _, expression := range condition.expressions {
			expr, err := expression.resolve(probe)
			if err != nil {
				problems = append(problems, fmt.Errorf("%s's condition: %w", what, err))
				continue
			}
			exprs = append(exprs, &expr)
		}
		*condition.into = joined(condition.op, exprs...)
	}

	return own.within(outer), errors.Join(problems...)
}

// placed is what a component that takes a place in its parent's grid adds
// to shown: the columns it spans and where it starts and sits.
type placed[C any] struct {
	shown[C]

	columnSpan  *schema.Responsive[schema.ColumnSpan]
	columnStart *schema.Responsive[int]
	columnOrder *schema.Responsive[int]
}

// ColumnSpan spans columns of its parent's grid, from 1 to 255. It spans
// all of them unless set.
func (p *placed[C]) ColumnSpan(columns int) C {
	p.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))}

	return p.self
}

// ColumnSpanFull spans every column of its parent's grid.
func (p *placed[C]) ColumnSpanFull() C {
	p.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}

	return p.self
}

// ResponsiveColumnSpan spans columns of its parent's grid by the
// container's size, as ColumnSpan does at every size.
func (p *placed[C]) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) C {
	p.columnSpan = &span

	return p.self
}

// ColumnStart starts it at a column of its parent's grid, which may follow
// the container's size.
func (p *placed[C]) ColumnStart(start schema.Responsive[int]) C {
	p.columnStart = &start

	return p.self
}

// ColumnOrder sets where it sits in its parent's grid's order: before the
// others below zero, after them above it.
func (p *placed[C]) ColumnOrder(order schema.Responsive[int]) C {
	p.columnOrder = &order

	return p.self
}

// builtin converts a layout's schema into the open component that a form
// carries.
func builtin(component schema.BuiltinComponent, inputs []bind.Input, problems ...error) (schema.Component, []bind.Input, error) {
	converted, err := schema.ComponentOf(component)

	return converted, inputs, errors.Join(append(problems, err)...)
}

// flagOn returns a pointer to true when on, for a prop that is off unless
// set.
func flagOn(on bool) *bool {
	if !on {
		return nil
	}

	return new(true)
}

// textOrNil returns a pointer to text unless it is empty.
func textOrNil(text string) *string {
	if text == "" {
		return nil
	}

	return new(text)
}
