package form

import (
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// What a layout holds takes it on, so that a field that its layout hides or disables submits nothing.
type visibility struct {
	hiddenOn    []schema.Operation
	visibleWhen *schema.Expr
	hiddenWhen  *schema.Expr
	visibleFor  []*bind.Ability
	// What its layouts lock the fields by.
	editableFor  []*bind.Ability
	disabledWhen *schema.Expr
	// The checks of its layouts' VisibleFunc over the record that an infolist shows.
	visibleOn []func(record any) bool
	adjusting *adjusting
	// lazy is the key of the lazy section around the component, and infolist is false in a form.
	lazy     string
	infolist bool
}

func (v visibility) within(outer visibility) visibility {
	return visibility{
		hiddenOn:     appendNew(slices.Clone(v.hiddenOn), outer.hiddenOn...),
		visibleWhen:  joined(schema.ExprOpAnd, v.visibleWhen, outer.visibleWhen),
		hiddenWhen:   joined(schema.ExprOpOr, v.hiddenWhen, outer.hiddenWhen),
		visibleFor:   slices.Concat(v.visibleFor, outer.visibleFor),
		editableFor:  slices.Concat(v.editableFor, outer.editableFor),
		disabledWhen: joined(schema.ExprOpOr, v.disabledWhen, outer.disabledWhen),
		visibleOn:    slices.Concat(v.visibleOn, outer.visibleOn),
		adjusting:    cmp.Or(v.adjusting, outer.adjusting),
		lazy:         cmp.Or(v.lazy, outer.lazy),
		infolist:     v.infolist || outer.infolist,
	}
}

func (v visibility) isZero() bool {
	return len(v.hiddenOn) == 0 && v.visibleWhen == nil && v.hiddenWhen == nil && len(v.visibleFor) == 0 &&
		len(v.editableFor) == 0 && v.disabledWhen == nil
}

func (v visibility) schema() schema.Visibility {
	return schema.Visibility{HiddenOn: v.hiddenOn, VisibleWhen: v.visibleWhen, HiddenWhen: v.hiddenWhen}
}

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

func (f *field[Self]) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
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

func shownWithin(component schema.Component, inputs []bind.Input, outer visibility) (schema.Component, []bind.Input, error) {
	if outer.isZero() {
		return component, inputs, nil
	}
	var own visibility
	for key, into := range map[string]any{"hiddenOn": &own.hiddenOn, "visibleWhen": &own.visibleWhen, "hiddenWhen": &own.hiddenWhen, "disabledWhen": &own.disabledWhen} {
		if value, ok := component.Props[key]; ok {
			if err := json.Unmarshal(value, into); err != nil {
				return component, nil, err
			}
		}
	}
	shown := own.within(outer)
	props := map[string]any{"hiddenOn": shown.hiddenOn, "visibleWhen": shown.visibleWhen, "hiddenWhen": shown.hiddenWhen}
	// Only a field is disabled, and a component around several writes nothing itself.
	if len(inputs) > 0 {
		props["disabledWhen"] = shown.disabledWhen
	}
	if err := setProps(&component, props); err != nil {
		return component, nil, err
	}
	for i := range inputs {
		input := &inputs[i]
		input.VisibleFor = bind.AllOf(append([]*bind.Ability{input.VisibleFor}, outer.visibleFor...)...)
		input.EditableFor = bind.AllOf(append([]*bind.Ability{input.EditableFor}, outer.editableFor...)...)
		input.HiddenOn = appendNew(slices.Clone(input.HiddenOn), outer.hiddenOn...)
		input.Unwritten = appendNew(input.Unwritten, outer.hiddenOn...)
		input.Conditions.VisibleWhen = joined(schema.ExprOpAnd, input.Conditions.VisibleWhen, outer.visibleWhen)
		input.Conditions.HiddenWhen = joined(schema.ExprOpOr, input.Conditions.HiddenWhen, outer.hiddenWhen)
		input.Conditions.DisabledWhen = joined(schema.ExprOpOr, input.Conditions.DisabledWhen, outer.disabledWhen)
	}

	return component, inputs, nil
}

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

func bindChildren(probe *bind.Probe, outer visibility, components []Component) ([]schema.Component, []bind.Input, error) {
	children := []schema.Component{}
	var inputs []bind.Input
	var problems []error
	for _, component := range components {
		child, bound, err := component.bindWithin(probe, outer)
		if err != nil {
			problems = append(problems, component.declaredAt().At(err))
			continue
		}
		gate(&child, component, outer)
		// A layout's bound inputs include those of all its descendants.
		if hidden, ok := component.(*Hidden); !ok || hidden.fill == nil {
			children = append(children, child)
		}
		inputs = append(inputs, bound...)
	}
	tellDays(inputs)

	return children, inputs, errors.Join(problems...)
}

func gate(child *schema.Component, component any, outer visibility) {
	if gated, ok := component.(interface {
		audienceCheck() (*bind.Ability, func(record any) bool)
	}); ok {
		if user, record := gated.audienceCheck(); user != nil || record != nil {
			outer.adjusting.mark(child, bind.Adjustment{VisibleFor: user, VisibleOn: record})
		}
	}
	if conditional, ok := component.(interface {
		recordCondition() func(record any) bool
	}); ok {
		if condition := conditional.recordCondition(); condition != nil {
			outer.adjusting.mark(child, bind.Adjustment{VisibleOn: condition, ReadsRecord: true})
		}
	}
}

// Reports whether the conditions of an infolist's component show it on a record.
func conditionOn(visibleWhen, hiddenWhen *schema.Expr) func(record any) bool {
	return func(record any) bool {
		attributes, err := wire.Record(record)
		if err != nil {
			return false
		}
		values := make(map[string]any, len(attributes))
		for column, encoded := range attributes {
			var value any
			if json.Unmarshal(encoded, &value) == nil {
				values[column] = value
			}
		}

		return (visibleWhen == nil || visibleWhen.Evaluate(values)) && (hiddenWhen == nil || !hiddenWhen.Evaluate(values))
	}
}

type audience struct {
	visibleFor   *bind.Ability
	visibleOn    func(record any) bool
	visibleModel reflect.Type
}

func (a *audience) audienceCheck() (*bind.Ability, func(record any) bool) {
	return a.visibleFor, a.visibleOn
}

func (a *audience) restrict(probe *bind.Probe, shown visibility, what string) (visibility, error) {
	if err := a.visibleFor.Problem(what + "'s VisibleFor"); err != nil {
		return shown, err
	}
	if a.visibleFor != nil {
		shown.visibleFor = append(slices.Clone(shown.visibleFor), a.visibleFor)
	}
	if a.visibleOn == nil {
		return shown, nil
	}
	switch {
	case !shown.infolist:
		return shown, fmt.Errorf("%s's VisibleFunc shows it by the record that the View page shows: put it in the resource's Infolist, or hide it from the form with VisibleFor", what)
	case a.visibleModel != probe.Type():
		return shown, fmt.Errorf("%s's VisibleFunc reads a *%s, but it shows the records of %s: write it over *%s", what, a.visibleModel.Name(), probe.Model(), probe.Model())
	}
	shown.visibleOn = append(slices.Clone(shown.visibleOn), a.visibleOn)

	return shown, nil
}

type layout[Self any] struct {
	placed[Self]
	audience
}

// VisibleFor shows it, with the components it holds, only to the users whom
// ability allows, a policy's function without a record, as a field's
// VisibleFor does. For any other user the pages leave it out, and the panel
// neither validates nor writes its fields.
func (l *layout[Self]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	l.visibleFor = bind.AbilityOf(ability)

	return l.self
}

// VisibleFunc shows it, with the entries it holds, only on the records of M
// for which visible holds, as an entry's VisibleFunc does: on any other
// record the View page leaves it out, with its entries' values. An
// infolist's layout alone takes it.
func (l *layout[Self]) VisibleFunc[M any](visible func(record *M) bool) Self {
	l.visibleModel = reflect.TypeFor[M]()
	l.visibleOn = func(record any) bool { return visible(rows.As[M](record)) }

	return l.self
}

func (l *layout[Self]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
	shown, err := l.shown.visibility(probe, outer, what)
	restricted, restrictErr := l.restrict(probe, shown, what)

	return restricted, errors.Join(err, restrictErr)
}

type pane[Self any] struct {
	shown[Self]
	audience
}

// VisibleFor shows it, with the components it holds, only to the users whom
// ability allows, as a layout's VisibleFor does.
func (p *pane[Self]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	p.visibleFor = bind.AbilityOf(ability)

	return p.self
}

// VisibleFunc shows it, with the entries it holds, only on the records of M
// for which visible holds, as a layout's VisibleFunc does.
func (p *pane[Self]) VisibleFunc[M any](visible func(record *M) bool) Self {
	p.visibleModel = reflect.TypeFor[M]()
	p.visibleOn = func(record any) bool { return visible(rows.As[M](record)) }

	return p.self
}

func (p *pane[Self]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
	shown, err := p.shown.visibility(probe, outer, what)
	restricted, restrictErr := p.restrict(probe, shown, what)

	return restricted, errors.Join(err, restrictErr)
}

// The lock of what holds a form's fields, which they take on as their own.
type lock struct {
	editableFor  []*bind.Ability
	disabledWhen []*Expression
}

func (l *lock) lockWithin(probe *bind.Probe, shown visibility, what string) (visibility, error) {
	if len(l.editableFor) == 0 && len(l.disabledWhen) == 0 {
		return shown, nil
	}
	if shown.infolist {
		return shown, fmt.Errorf("%s locks a form's fields with EditableFor or DisabledWhen, and an infolist has none: leave them off", what)
	}
	disabledWhen, err := joinedIn(probe, schema.ExprOpOr, l.disabledWhen, what)
	problems := []error{err}
	for _, ability := range l.editableFor {
		problems = append(problems, ability.Problem(what+"'s EditableFor"))
	}

	return visibility{editableFor: l.editableFor, disabledWhen: disabledWhen}.within(shown), errors.Join(problems...)
}

type fieldLayout[Self any] struct {
	layout[Self]
	lock
}

// EditableFor lets only the users whom ability allows change the fields it
// holds, as a field's EditableFor does. Any other user sees them read-only,
// and the panel neither validates nor writes them. Each call adds an ability
// that must allow the user, as does a field's own.
func (l *fieldLayout[Self]) EditableFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	l.editableFor = append(l.editableFor, bind.AbilityOf(ability))

	return l.self
}

// DisabledWhen disables the fields it holds while expression holds over the
// form's values, so that they submit nothing, as a field's DisabledWhen does.
// Each call adds an expression that disables them, as does a field's own.
func (l *fieldLayout[Self]) DisabledWhen(expression *Expression) Self {
	l.disabledWhen = append(l.disabledWhen, expression)

	return l.self
}

func (l *fieldLayout[Self]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
	shown, err := l.layout.visibility(probe, outer, what)
	locked, lockErr := l.lockWithin(probe, shown, what)

	return locked, errors.Join(err, lockErr)
}

type fieldPane[Self any] struct {
	pane[Self]
	lock
}

// EditableFor lets only the users whom ability allows change the fields it
// holds, as a layout's EditableFor does.
func (p *fieldPane[Self]) EditableFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	p.editableFor = append(p.editableFor, bind.AbilityOf(ability))

	return p.self
}

// DisabledWhen disables the fields it holds while expression holds over the
// form's values, as a layout's DisabledWhen does.
func (p *fieldPane[Self]) DisabledWhen(expression *Expression) Self {
	p.disabledWhen = append(p.disabledWhen, expression)

	return p.self
}

func (p *fieldPane[Self]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
	shown, err := p.pane.visibility(probe, outer, what)
	locked, lockErr := p.lockWithin(probe, shown, what)

	return locked, errors.Join(err, lockErr)
}

type shown[Self any] struct {
	self        Self
	site        callsite.Site
	hiddenOn    []schema.Operation
	visibleWhen []*Expression
	hiddenWhen  []*Expression
	// Its conditions over the record that an infolist shows, once bound there.
	onRecord func(record any) bool
}

func (s *shown[Self]) declaredAt() callsite.Site { return s.site }

func (s *shown[Self]) recordCondition() func(record any) bool { return s.onRecord }

// HiddenOn hides it, with the components it holds, on the pages of
// operations.
func (s *shown[Self]) HiddenOn(operations ...schema.Operation) Self {
	s.hiddenOn = appendNew(s.hiddenOn, operations...)

	return s.self
}

// VisibleWhen shows it, with the components it holds, only while expression
// holds over the form's values, or over the record that a View page's infolist
// shows. Each call adds an expression that must hold.
func (s *shown[Self]) VisibleWhen(expression *Expression) Self {
	s.visibleWhen = append(s.visibleWhen, expression)

	return s.self
}

// HiddenWhen hides it, with the components it holds, while expression holds
// over the form's values, or over the record that a View page's infolist shows.
// Each call adds an expression that hides it.
func (s *shown[Self]) HiddenWhen(expression *Expression) Self {
	s.hiddenWhen = append(s.hiddenWhen, expression)

	return s.self
}

func (s *shown[Self]) visibility(probe *bind.Probe, outer visibility, what string) (visibility, error) {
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
		expr, err := joinedIn(probe, condition.op, condition.expressions, what)
		*condition.into = expr
		problems = append(problems, err)
	}
	// The record stays as it is on the page, so the server decides.
	if outer.infolist && (own.visibleWhen != nil || own.hiddenWhen != nil) {
		s.onRecord = conditionOn(own.visibleWhen, own.hiddenWhen)
		own.visibleOn = append(own.visibleOn, s.onRecord)
		own.visibleWhen, own.hiddenWhen = nil, nil
	}

	return own.within(outer), errors.Join(problems...)
}

func joinedIn(probe *bind.Probe, op schema.ExprOp, expressions []*Expression, what string) (*schema.Expr, error) {
	var exprs []*schema.Expr
	var problems []error
	for _, expression := range expressions {
		expr, err := expression.resolve(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("%s's condition: %w", what, err))
			continue
		}
		exprs = append(exprs, &expr)
	}

	return joined(op, exprs...), errors.Join(problems...)
}

type placed[Self any] struct {
	shown[Self]

	columnSpan  *schema.Responsive[schema.ColumnSpan]
	columnStart *schema.Responsive[int]
	columnOrder *schema.Responsive[int]
}

// ColumnSpan spans columns of its parent's grid, from 1 to 255. It spans
// all of them unless set.
func (p *placed[Self]) ColumnSpan(columns int) Self {
	p.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))}

	return p.self
}

// ColumnSpanFull spans every column of its parent's grid.
func (p *placed[Self]) ColumnSpanFull() Self {
	p.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}

	return p.self
}

// ResponsiveColumnSpan spans columns of its parent's grid by the
// container's size, as ColumnSpan does at every size.
func (p *placed[Self]) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) Self {
	p.columnSpan = &span

	return p.self
}

// ColumnStart starts it at a column of its parent's grid, which may follow
// the container's size.
func (p *placed[Self]) ColumnStart(start schema.Responsive[int]) Self {
	p.columnStart = new(grid.Counts(start))

	return p.self
}

// ColumnOrder sets where it sits in its parent's grid's order: before the
// others below zero, after them above it.
func (p *placed[Self]) ColumnOrder(order schema.Responsive[int]) Self {
	p.columnOrder = &order

	return p.self
}

func builtin(component schema.BuiltinComponent, inputs []bind.Input, problems ...error) (schema.Component, []bind.Input, error) {
	converted, err := schema.ComponentOf(component)

	return converted, inputs, errors.Join(append(problems, err)...)
}
