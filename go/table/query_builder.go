package table

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"math"
	"math/big"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"

	"go.laravel.com/date"
	"go.laravel.com/numeric"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// The limits of a query builder's tree: how many rules it holds, and how
// deep its "or" blocks nest.
const (
	MaxRules = 100
	MaxDepth = 5
)

// As a search's term.
const maxRuleText = 1000

// Ends the operator that keeps the records that the operator without it doesn't.
const inverse = ".inverse"

// QueryBuilder is a filter that keeps the records that a tree of rules
// matches, ?filter[builder][0][constraint]=title&…[operator]=contains&…[value]=rust:
// each rule applies one of the builder's constraints, and an "or" block,
// ?filter[builder][1][or][0][0][…], keeps the records that any of its groups
// of rules matches. A tree with an unknown constraint or operator, a rule
// without its value, or more rules or depth than the builder takes filters
// nothing.
type QueryBuilder struct {
	filter

	constraints       []Constraint
	constraintLabels  map[string]func(ctx context.Context) string
	constraintOptions map[string]map[string]func(ctx context.Context) string
	maxRules          int
	maxDepth          int
	problems          []error
}

// NewQueryBuilder returns a query builder without constraints, which reads
// ?filter[builder].
func NewQueryBuilder() *QueryBuilder {
	return &QueryBuilder{filter: newFilter("builder"), maxRules: MaxRules, maxDepth: MaxDepth}
}

// Name sets the filter's key in the query string, ?filter[name]=, in place
// of builder.
func (b *QueryBuilder) Name(name string) *QueryBuilder {
	b.name = name

	return b
}

// AlwaysVisible shows the builder whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (b *QueryBuilder) AlwaysVisible() *QueryBuilder {
	b.alwaysOn = true

	return b
}

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (b *QueryBuilder) Promoted() *QueryBuilder {
	b.promoted = true

	return b
}

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (b *QueryBuilder) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *QueryBuilder {
	b.visibleFor = bind.AbilityOf(ability)

	return b
}

// Label sets the builder's label.
func (b *QueryBuilder) Label[T i18n.Words](label T) *QueryBuilder {
	b.label, b.labelKey = messages.WordsOf(label)

	return b
}

// Constraints adds constraints after the ones the builder already has,
// which its rules may apply.
func (b *QueryBuilder) Constraints(constraints ...Constraint) *QueryBuilder {
	b.constraints = append(b.constraints, constraints...)

	return b
}

// MaxRules lowers the most rules that the builder takes, MaxRules without
// it.
func (b *QueryBuilder) MaxRules(rules int) *QueryBuilder {
	if rules < 1 || rules > MaxRules {
		b.problems = append(b.problems, fmt.Errorf("a query builder takes from 1 to %d rules, not %d", MaxRules, rules))
	}
	b.maxRules = rules

	return b
}

// MaxDepth lowers how deep the builder's rules nest, MaxDepth without it. A
// depth of 1 offers no "or" block.
func (b *QueryBuilder) MaxDepth(depth int) *QueryBuilder {
	if depth < 1 || depth > MaxDepth {
		b.problems = append(b.problems, fmt.Errorf("a query builder nests from 1 to %d levels, not %d", MaxDepth, depth))
	}
	b.maxDepth = depth

	return b
}

func (b *QueryBuilder) adjustment() bind.TableAdjustment {
	adjustment := b.filter.adjustment()
	adjustment.Constraints = b.constraintLabels
	adjustment.ConstraintOptions = b.constraintOptions

	return adjustment
}

func (b *QueryBuilder) bind(probe *bind.Probe) (schema.Filter, bind.Filter, error) {
	problems := slices.Clone(b.problems)
	props := schema.QueryBuilderProps{Constraints: []schema.QueryConstraint{}, MaxRules: b.maxRules, MaxDepth: b.maxDepth}
	var bound []boundConstraint
	labels := map[string]func(ctx context.Context) string{}
	options := map[string]map[string]func(ctx context.Context) string{}
	for _, declared := range b.constraints {
		shown, constraint, err := declared.bindConstraint(probe)
		if err != nil {
			problems = append(problems, declared.declaredAt().At(callsite.Within("the "+b.name+" query builder", err)))
			continue
		}
		if slices.ContainsFunc(bound, func(other boundConstraint) bool { return other.name == constraint.name }) {
			problems = append(problems, fmt.Errorf("the %s query builder has two constraints named %s: keep one", b.name, constraint.name))
			continue
		}
		props.Constraints = append(props.Constraints, shown)
		bound = append(bound, constraint)
		if label := bind.MessageOf(declared.requestLabel()); label != nil {
			labels[constraint.name] = label
		} else if !declared.labelled() {
			labels[constraint.name] = i18n.AttributeLabel(constraint.name).Message
		}
		if keys := declared.requestOptions().Messages(); keys != nil {
			options[constraint.name] = keys
		}
	}
	shown := schema.QueryBuilder{FilterBase: b.base(b.name, cmp.Or(b.label, bind.Field{Column: b.name}.Label())), QueryBuilderProps: props}
	filter, err := schema.FilterOf(schema.BuiltinFilter{QueryBuilder: &shown})
	problems = append(problems, err)
	rules := tree{constraints: bound, maxRules: b.maxRules, maxDepth: b.maxDepth}
	b.constraintLabels, b.constraintOptions = labels, options

	return filter, rules.filter(b.name, props.Constraints), errors.Join(problems...)
}

func (rules tree) filter(name string, constraints []schema.QueryConstraint) bind.Filter {
	return bind.Filter{
		Name:      name,
		Constrain: rules.constrain,
		WithoutColumns: func(filter *bind.Filter, withheld []string) error {
			kept := tree{maxRules: rules.maxRules, maxDepth: rules.maxDepth}
			shown := []schema.QueryConstraint{}
			for i, constraint := range rules.constraints {
				if !slices.Contains(withheld, constraint.name) && !slices.Contains(withheld, constraint.foreignKey) {
					kept.constraints = append(kept.constraints, constraint)
					shown = append(shown, constraints[i])
				}
			}
			encoded, err := json.Marshal(shown)
			*filter = kept.filter(filter.Name, shown)
			filter.Constraints = encoded
			return err
		},
	}
}

type tree struct {
	constraints []boundConstraint
	maxRules    int
	maxDepth    int
}

func (t tree) constrain(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
	rules := 0
	constraints, ok := t.group(ctx, value, 1, &rules)
	if !ok {
		return nil, nil
	}
	return constraints, nil
}

func (t tree) group(ctx context.Context, value schema.FilterValue, depth int, rules *int) ([]bind.Constraint, bool) {
	if depth > t.maxDepth {
		return nil, false
	}
	positioned, ok := positions(value)
	if !ok {
		return nil, false
	}
	var constraints []bind.Constraint
	for _, rule := range positioned {
		if rule.Fields == nil {
			return nil, false
		}
		if or, ok := rule.Fields["or"]; ok {
			blocks, ok := positions(or)
			if !ok {
				return nil, false
			}
			var groups [][]bind.Constraint
			for _, block := range blocks {
				group, ok := t.group(ctx, block, depth+1, rules)
				if !ok {
					return nil, false
				}
				groups = append(groups, group)
			}
			if len(groups) > 0 {
				constraints = append(constraints, bind.Constraint{Op: bind.ConstraintAny, Groups: groups})
			}
			continue
		}
		if *rules++; *rules > t.maxRules {
			return nil, false
		}
		name, operator := rule.Fields["constraint"], rule.Fields["operator"]
		at := slices.IndexFunc(t.constraints, func(constraint boundConstraint) bool { return constraint.name == name.Value })
		if at < 0 || name.Value == "" {
			return nil, false
		}
		constraint := t.constraints[at]
		named, inverted := strings.CutSuffix(operator.Value, inverse)
		if !slices.Contains(constraint.operators, schema.QueryOperator(named)) {
			return nil, false
		}
		applied, ok := constraint.apply(ctx, schema.QueryOperator(named), rule.Fields["value"])
		if !ok {
			return nil, false
		}
		if inverted {
			applied = invert(applied)
			if keepsNull[schema.QueryOperator(named)] {
				null := bind.Constraint{Column: applied.Column, Op: bind.ConstraintNull}
				applied = bind.Constraint{Op: bind.ConstraintAny, Groups: [][]bind.Constraint{{null}, {applied}}}
			}
		}
		constraints = append(constraints, applied)
	}

	return constraints, true
}

func positions(value schema.FilterValue) ([]schema.FilterValue, bool) {
	type positioned struct {
		at    uint64
		value schema.FilterValue
	}
	var fields []positioned
	for key, field := range value.Fields {
		at, err := strconv.ParseUint(key, 10, 32)
		if err != nil {
			return nil, false
		}
		fields = append(fields, positioned{at, field})
	}
	if value.Fields == nil && (value.Value != "" || len(value.Values) > 0) {
		return nil, false
	}
	slices.SortFunc(fields, func(a, b positioned) int { return cmp.Compare(a.at, b.at) })
	values := make([]schema.FilterValue, len(fields))
	for i, field := range fields {
		values[i] = field.value
	}

	return values, true
}

// The operators whose inverse keeps the records without a value: they aren't
// the value either, but they are neither below nor above a bound.
var keepsNull = map[schema.QueryOperator]bool{
	schema.QueryOperatorContains:   true,
	schema.QueryOperatorStartsWith: true,
	schema.QueryOperatorEndsWith:   true,
	schema.QueryOperatorEquals:     true,
	schema.QueryOperatorIs:         true,
}

// Those that hold no value pass neither, as SQL's not does.
func invert(constraint bind.Constraint) bind.Constraint {
	opposite := map[bind.ConstraintOp]bind.ConstraintOp{
		bind.ConstraintNotNull: bind.ConstraintNull,
		bind.ConstraintEq:      bind.ConstraintNe,
		bind.ConstraintIn:      bind.ConstraintNotIn,
		bind.ConstraintGt:      bind.ConstraintLe,
		bind.ConstraintGe:      bind.ConstraintLt,
		bind.ConstraintLt:      bind.ConstraintGe,
		bind.ConstraintLe:      bind.ConstraintGt,
		bind.ConstraintLike:    bind.ConstraintNotLike,
		bind.ConstraintBetween: bind.ConstraintNotBetween,
		bind.ConstraintHas:     bind.ConstraintDoesntHave,
		bind.ConstraintNever:   bind.ConstraintHeld,
		bind.ConstraintHeld:    bind.ConstraintNever,
	}
	if constraint.Op == bind.ConstraintEq {
		if held, ok := constraint.Values[0].(bool); ok {
			constraint.Values = []any{!held}
			return constraint
		}
	}
	constraint.Op = opposite[constraint.Op]

	return constraint
}

// Constraint is what a query builder's rules may constrain: a column of the
// table's model, such as a [TextConstraint], or a relationship.
type Constraint interface {
	bindConstraint(probe *bind.Probe) (schema.QueryConstraint, boundConstraint, error)
	declaredAt() callsite.Site
	requestLabel() *i18n.Label
	// labelled reports whether the constraint sets a label of its own.
	labelled() bool
	requestOptions() messages.Labels
}

type boundConstraint struct {
	name string
	// Of a belongs_to relationship, "" for any other constraint.
	foreignKey string
	operators  []schema.QueryOperator
	apply      func(ctx context.Context, operator schema.QueryOperator, value schema.FilterValue) (bind.Constraint, bool)
}

type constraintBase struct {
	site      callsite.Site
	ptr       any
	label     string
	labelKey  *i18n.Label
	operators []schema.QueryOperator
	nullable  bool
	problems  []error
}

func newConstraint(ptr any) constraintBase { return constraintBase{site: callsite.Here(), ptr: ptr} }

func (c *constraintBase) declaredAt() callsite.Site { return c.site }

func (c *constraintBase) requestLabel() *i18n.Label { return c.labelKey }

func (c *constraintBase) labelled() bool { return c.label != "" }

func (c *constraintBase) requestOptions() messages.Labels { return nil }

func (c *constraintBase) resolve(probe *bind.Probe, kind schema.QueryConstraintKind, defaults []schema.QueryOperator, accepts func(t reflect.Type) bool) (bind.Field, schema.QueryConstraint, []schema.QueryOperator, error) {
	field, err := probe.Resolve(c.ptr)
	if err != nil {
		return bind.Field{}, schema.QueryConstraint{}, nil, err
	}
	held := field.Type
	if held.Kind() == reflect.Pointer {
		held = held.Elem()
	}
	if !accepts(held) {
		return bind.Field{}, schema.QueryConstraint{}, nil, fmt.Errorf("a %s constraint can't compare the %s column, whose type is %s", kind, field.Column, field.Type)
	}
	offered := slices.Clone(defaults)
	if c.nullable || field.Type.Kind() == reflect.Pointer && kind != schema.QueryConstraintKindNumber && kind != schema.QueryConstraintKindSelect {
		offered = append(offered, schema.QueryOperatorIsFilled)
	}
	operators := offered
	if c.operators != nil {
		operators = nil
		for _, operator := range c.operators {
			if !slices.Contains(offered, operator) {
				return bind.Field{}, schema.QueryConstraint{}, nil, fmt.Errorf("the %s constraint can't offer %s", field.Column, operator)
			}
			if !slices.Contains(operators, operator) {
				operators = append(operators, operator)
			}
		}
		if len(operators) == 0 {
			return bind.Field{}, schema.QueryConstraint{}, nil, fmt.Errorf("the %s constraint needs an operator", field.Column)
		}
	}
	shown := schema.QueryConstraint{Name: field.Column, Label: cmp.Or(c.label, field.Label()), Kind: kind, Operators: operators}

	return field, shown, operators, errors.Join(c.problems...)
}

// TextConstraint compares a text column: it contains, starts with, ends
// with or equals the rule's text, whatever its case, and on a column that
// may hold NULL, it is filled.
type TextConstraint struct{ constraintBase }

// NewTextConstraint returns a constraint on the column of field, a pointer
// to a string field of the probe.
func NewTextConstraint[V any](field *V) *TextConstraint {
	return &TextConstraint{newConstraint(field)}
}

// Label sets what the builder calls the constraint, its column's name in
// sentence case without it.
func (c *TextConstraint) Label[T i18n.Words](label T) *TextConstraint {
	c.label, c.labelKey = messages.WordsOf(label)

	return c
}

// Operators offers these of the constraint's operators alone, in order.
func (c *TextConstraint) Operators(operators ...schema.QueryOperator) *TextConstraint {
	c.operators = operators

	return c
}

func (c *TextConstraint) bindConstraint(probe *bind.Probe) (schema.QueryConstraint, boundConstraint, error) {
	field, shown, operators, err := c.resolve(probe, schema.QueryConstraintKindText,
		[]schema.QueryOperator{schema.QueryOperatorContains, schema.QueryOperatorStartsWith, schema.QueryOperatorEndsWith, schema.QueryOperatorEquals},
		func(t reflect.Type) bool { return t.Kind() == reflect.String })

	return shown, boundConstraint{name: field.Column, operators: operators, apply: func(_ context.Context, operator schema.QueryOperator, value schema.FilterValue) (bind.Constraint, bool) {
		if operator == schema.QueryOperatorIsFilled {
			return bind.Constraint{Column: field.Column, Op: bind.ConstraintNotNull}, true
		}
		text := strings.TrimSpace(value.Value)
		if text == "" || utf8.RuneCountInString(text) > maxRuleText {
			return bind.Constraint{}, false
		}
		like := func(pattern string) bind.Constraint {
			return bind.Constraint{Column: field.Column, Op: bind.ConstraintLike, Values: []any{pattern}}
		}
		switch operator {
		case schema.QueryOperatorContains:
			return like(dialect.Pattern(text)), true
		case schema.QueryOperatorStartsWith:
			return like(dialect.Escaped(text) + "%"), true
		case schema.QueryOperatorEndsWith:
			return like("%" + dialect.Escaped(text)), true
		case schema.QueryOperatorEquals:
			return bind.Constraint{Column: field.Column, Op: bind.ConstraintEq, Values: []any{text}}, true
		}
		return bind.Constraint{}, false
	}}, err
}

// NumberConstraint compares a number column: it is at least, at most or
// equal to the rule's number, and once Nullable, it is filled.
type NumberConstraint struct{ constraintBase }

// NewNumberConstraint returns a constraint on the column of field, a
// pointer to a number field of the probe.
func NewNumberConstraint[V any](field *V) *NumberConstraint {
	return &NumberConstraint{newConstraint(field)}
}

// Label sets what the builder calls the constraint.
func (c *NumberConstraint) Label[T i18n.Words](label T) *NumberConstraint {
	c.label, c.labelKey = messages.WordsOf(label)

	return c
}

// Operators offers these of the constraint's operators alone, in order.
func (c *NumberConstraint) Operators(operators ...schema.QueryOperator) *NumberConstraint {
	c.operators = operators

	return c
}

// Nullable offers is filled, for a column that may hold NULL.
func (c *NumberConstraint) Nullable() *NumberConstraint {
	c.nullable = true

	return c
}

func isDecimal(t reflect.Type) bool {
	kind, ok := rows.KindOf(t)

	return ok && kind == rows.KindDecimal
}

func (c *NumberConstraint) bindConstraint(probe *bind.Probe) (schema.QueryConstraint, boundConstraint, error) {
	var whole, unsigned bool
	field, shown, operators, err := c.resolve(probe, schema.QueryConstraintKindNumber,
		[]schema.QueryOperator{schema.QueryOperatorIsMin, schema.QueryOperatorIsMax, schema.QueryOperatorEquals},
		func(t reflect.Type) bool {
			whole, unsigned = t.Kind() <= reflect.Uintptr, t.Kind() >= reflect.Uint && t.Kind() <= reflect.Uintptr
			return isNumber(t)
		})
	ops := map[schema.QueryOperator]bind.ConstraintOp{
		schema.QueryOperatorIsMin: bind.ConstraintGe, schema.QueryOperatorIsMax: bind.ConstraintLe, schema.QueryOperatorEquals: bind.ConstraintEq,
	}

	return shown, boundConstraint{name: field.Column, operators: operators, apply: func(_ context.Context, operator schema.QueryOperator, value schema.FilterValue) (bind.Constraint, bool) {
		if operator == schema.QueryOperatorIsFilled {
			return bind.Constraint{Column: field.Column, Op: bind.ConstraintNotNull}, true
		}
		text := strings.TrimSpace(value.Value)
		number, err := strconv.ParseFloat(text, 64)
		op, ok := ops[operator]
		if err != nil || !ok || math.IsInf(number, 0) || math.IsNaN(number) {
			return bind.Constraint{}, false
		}
		if whole {
			return wholeConstraint(field.Column, unsigned, op, text, number), true
		}
		compared := any(number)
		if exact, err := numeric.Parse(strings.TrimSpace(value.Value)); err == nil && isDecimal(field.Type) {
			compared = exact
		} else if number == math.Trunc(number) && math.Abs(number) < 1<<53 {
			compared = int64(number)
		}
		return bind.Constraint{Column: field.Column, Op: op, Values: []any{compared}}, true
	}}, err
}

// wholeConstraint compares an integer column with text, which reads as number: a bound with a fraction moves to the
// integer inside it, and one past an integer's range leaves every record that holds a value, or none, by its side.
func wholeConstraint(column string, unsigned bool, op bind.ConstraintOp, text string, number float64) bind.Constraint {
	never, always := bind.Constraint{Op: bind.ConstraintNever, Column: column}, bind.Constraint{Op: bind.ConstraintHeld, Column: column}
	exact := new(big.Rat)
	// A float rounds an integer past 2^53. Its exponent also tells a bound out of range without its digits.
	if math.Abs(number) < 1<<64 && number != 0 {
		if _, ok := exact.SetString(text); !ok {
			exact.SetFloat64(number)
		}
	} else if number != 0 {
		exact.SetFloat64(number)
	}
	// Div rounds down, since a Rat's denominator is positive.
	bound := new(big.Int).Div(exact.Num(), exact.Denom())
	if !exact.IsInt() {
		if op == bind.ConstraintEq {
			return never
		}
		if op == bind.ConstraintGe {
			bound.Add(bound, big.NewInt(1))
		}
	}
	if unsigned && bound.IsUint64() && !bound.IsInt64() {
		return bind.Constraint{Column: column, Op: op, Values: []any{bind.UnsignedWhole(bound.Uint64())}}
	}
	if !bound.IsInt64() {
		if op == bind.ConstraintGe && bound.Sign() < 0 || op == bind.ConstraintLe && bound.Sign() > 0 {
			return always
		}
		return never
	}

	return bind.Constraint{Column: column, Op: op, Values: []any{bind.Whole(bound.Int64())}}
}

// DateConstraint compares a date or an instant column by days, in the
// request's time zone: it is after, before or on the rule's day, in its
// month or in its year, and on a column that may hold NULL, it is filled.
type DateConstraint struct{ constraintBase }

// NewDateConstraint returns a constraint on the column of field, a pointer
// to a time.Time or a date.Date field of the probe.
func NewDateConstraint[V any](field *V) *DateConstraint {
	return &DateConstraint{newConstraint(field)}
}

// Label sets what the builder calls the constraint.
func (c *DateConstraint) Label[T i18n.Words](label T) *DateConstraint {
	c.label, c.labelKey = messages.WordsOf(label)

	return c
}

// Operators offers these of the constraint's operators alone, in order.
func (c *DateConstraint) Operators(operators ...schema.QueryOperator) *DateConstraint {
	c.operators = operators

	return c
}

func (c *DateConstraint) bindConstraint(probe *bind.Probe) (schema.QueryConstraint, boundConstraint, error) {
	var days bool
	field, shown, operators, err := c.resolve(probe, schema.QueryConstraintKindDate,
		[]schema.QueryOperator{schema.QueryOperatorIsAfter, schema.QueryOperatorIsBefore, schema.QueryOperatorIsDate, schema.QueryOperatorIsMonth, schema.QueryOperatorIsYear, schema.QueryOperatorIsRange},
		func(t reflect.Type) bool {
			days = t == reflect.TypeFor[date.Date]()
			return days || t == reflect.TypeFor[time.Time]()
		})

	return shown, boundConstraint{name: field.Column, operators: operators, apply: func(ctx context.Context, operator schema.QueryOperator, value schema.FilterValue) (bind.Constraint, bool) {
		column := field.Column
		if operator == schema.QueryOperatorIsFilled {
			return bind.Constraint{Column: column, Op: bind.ConstraintNotNull}, true
		}
		zone := i18n.Timezone(ctx)
		text := strings.TrimSpace(value.Value)
		between := func(first, last date.Date) (bind.Constraint, bool) {
			return bind.Constraint{Column: column, Op: bind.ConstraintBetween, Values: []any{end{day: first}.first(days, zone), end{day: last}.last(days, zone)}}, true
		}
		switch operator {
		case schema.QueryOperatorIsAfter, schema.QueryOperatorIsBefore, schema.QueryOperatorIsDate:
			day, err := date.Parse(text)
			if err != nil {
				return bind.Constraint{}, false
			}
			switch operator {
			case schema.QueryOperatorIsAfter:
				return bind.Constraint{Column: column, Op: bind.ConstraintGt, Values: []any{end{day: day}.last(days, zone)}}, true
			case schema.QueryOperatorIsBefore:
				return bind.Constraint{Column: column, Op: bind.ConstraintLt, Values: []any{end{day: day}.first(days, zone)}}, true
			}
			return between(day, day)
		case schema.QueryOperatorIsMonth:
			month, err := time.Parse("2006-1", text)
			if err != nil {
				return bind.Constraint{}, false
			}
			first := date.Of(month)
			return between(first, first.AddMonths(1).AddDays(-1))
		case schema.QueryOperatorIsYear:
			year, err := strconv.Atoi(text)
			if err != nil || year < 1 || year > 9999 {
				return bind.Constraint{}, false
			}
			first := date.Date{Year: year, Month: time.January, Day: 1}
			return between(first, first.AddYears(1).AddDays(-1))
		case schema.QueryOperatorIsRange:
			if !isDateRange(text) {
				return bind.Constraint{}, false
			}
			first, last := rangeEnds(schema.DateRange(text), date.TodayIn(ctx, zone), codes.WeekStart(i18n.FormattingLocale(ctx)))
			return betweenEnds(column, first, last, days, zone)
		}
		return bind.Constraint{}, false
	}}, err
}

// BooleanConstraint keeps the records whose bool column is true, or with
// its inverse, false.
type BooleanConstraint struct{ constraintBase }

// NewBooleanConstraint returns a constraint on the column of field, a
// pointer to a bool field of the probe.
func NewBooleanConstraint[V any](field *V) *BooleanConstraint {
	return &BooleanConstraint{newConstraint(field)}
}

// Label sets what the builder calls the constraint.
func (c *BooleanConstraint) Label[T i18n.Words](label T) *BooleanConstraint {
	c.label, c.labelKey = messages.WordsOf(label)

	return c
}

func (c *BooleanConstraint) bindConstraint(probe *bind.Probe) (schema.QueryConstraint, boundConstraint, error) {
	field, shown, _, err := c.resolve(probe, schema.QueryConstraintKindBoolean, []schema.QueryOperator{schema.QueryOperatorIsTrue},
		func(t reflect.Type) bool { return t.Kind() == reflect.Bool })
	shown.Operators = []schema.QueryOperator{schema.QueryOperatorIsTrue}

	return shown, boundConstraint{name: field.Column, operators: shown.Operators, apply: func(_ context.Context, operator schema.QueryOperator, _ schema.FilterValue) (bind.Constraint, bool) {
		return bind.Constraint{Column: field.Column, Op: bind.ConstraintEq, Values: []any{true}}, operator == schema.QueryOperatorIsTrue
	}}, err
}

// SelectConstraint keeps the records whose column holds one of the rule's
// choices, which Options or EnumOptions offers, and once Nullable, those that
// hold any.
type SelectConstraint struct {
	constraintBase

	options    []schema.SelectOption
	optionKeys messages.Labels
}

// NewSelectConstraint returns a constraint on the column of field, a
// pointer to a field of the probe.
func NewSelectConstraint[V any](field *V) *SelectConstraint {
	return &SelectConstraint{constraintBase: newConstraint(field)}
}

// Label sets what the builder calls the constraint.
func (c *SelectConstraint) Label[T i18n.Words](label T) *SelectConstraint {
	c.label, c.labelKey = messages.WordsOf(label)

	return c
}

// Options sets the choices, in the order they show, as
// form.Option("draft", "Draft") gives each. Only these values constrain the
// list.
func (c *SelectConstraint) Options(options ...form.SelectOption) *SelectConstraint {
	c.options, c.optionKeys = shownOptions(options)

	return c
}

// EnumOptions sets the choices to values, such as constants of an enum type,
// labelled by their Label method, as a select filter's EnumOptions does.
func (c *SelectConstraint) EnumOptions[E i18n.Labeled[T], T i18n.Words](values ...E) *SelectConstraint {
	return c.Options(enumOptions[E, T](values)...)
}

func (c *SelectConstraint) requestOptions() messages.Labels { return c.optionKeys }

// Nullable offers is filled, for a column that may hold NULL.
func (c *SelectConstraint) Nullable() *SelectConstraint {
	c.nullable = true

	return c
}

func (c *SelectConstraint) bindConstraint(probe *bind.Probe) (schema.QueryConstraint, boundConstraint, error) {
	field, shown, operators, err := c.resolve(probe, schema.QueryConstraintKindSelect, []schema.QueryOperator{schema.QueryOperatorIs},
		func(reflect.Type) bool { return true })
	shown.Options = slices.Clone(c.options)
	held := field.Type
	if held != nil && held.Kind() == reflect.Pointer {
		held = held.Elem()
	}

	return shown, boundConstraint{name: field.Column, operators: operators, apply: func(_ context.Context, operator schema.QueryOperator, value schema.FilterValue) (bind.Constraint, bool) {
		if operator == schema.QueryOperatorIsFilled {
			return bind.Constraint{Column: field.Column, Op: bind.ConstraintNotNull}, true
		}
		chosen := value.Values
		if value.Value != "" {
			chosen = []string{value.Value}
		}
		var values []any
		for _, text := range chosen {
			offered := slices.ContainsFunc(c.options, func(option schema.SelectOption) bool { return option.Value == text })
			decoded, ok := decode(text, held)
			if !offered || !ok {
				return bind.Constraint{}, false
			}
			values = append(values, decoded)
		}
		return bind.Constraint{Column: field.Column, Op: bind.ConstraintIn, Values: values}, len(values) > 0
	}}, err
}

// RelationshipConstraint keeps the records that a relationship relates a
// record to, or with its inverse, none.
type RelationshipConstraint struct {
	site     callsite.Site
	relation func(probe *bind.Probe) (bind.Relation, error)
	label    string
	labelKey *i18n.Label
}

func (c *RelationshipConstraint) declaredAt() callsite.Site { return c.site }

func (c *RelationshipConstraint) requestLabel() *i18n.Label { return c.labelKey }

func (c *RelationshipConstraint) labelled() bool { return c.label != "" }

func (c *RelationshipConstraint) requestOptions() messages.Labels { return nil }

// NewRelationshipConstraint returns a constraint on relation, a pointer to
// a relationship's field of the probe, such as &p.Comments.
func NewRelationshipConstraint[R any](relation *R) *RelationshipConstraint {
	return &RelationshipConstraint{site: callsite.Here(), relation: func(probe *bind.Probe) (bind.Relation, error) { return probe.Relation(relation) }}
}

// Label sets what the builder calls the constraint, its relationship's name
// without it.
func (c *RelationshipConstraint) Label[T i18n.Words](label T) *RelationshipConstraint {
	c.label, c.labelKey = messages.WordsOf(label)

	return c
}

func (c *RelationshipConstraint) bindConstraint(probe *bind.Probe) (schema.QueryConstraint, boundConstraint, error) {
	relation, err := c.relation(probe)
	if err != nil {
		return schema.QueryConstraint{}, boundConstraint{}, err
	}
	operators := []schema.QueryOperator{schema.QueryOperatorIsFilled}
	shown := schema.QueryConstraint{
		Name: relation.Name, Label: cmp.Or(c.label, bind.Field{Column: relation.Name}.Label()),
		Kind: schema.QueryConstraintKindRelationship, Operators: operators,
	}
	var foreignKey string
	if relation.Kind == "belongs_to" {
		foreignKey = relation.ForeignKey
	}
	constraint := bind.Constraint{Column: relation.Name, Op: bind.ConstraintHas}
	// A morph-to relates records of several tables, which the constraint counts whole.
	if related, err := probe.RelatedColumnOf(relation, ""); err == nil {
		related.Scope = relation.Scope
		constraint.Related = &related
	}

	return shown, boundConstraint{name: relation.Name, foreignKey: foreignKey, operators: operators, apply: func(_ context.Context, operator schema.QueryOperator, _ schema.FilterValue) (bind.Constraint, bool) {
		return constraint, operator == schema.QueryOperatorIsFilled
	}}, nil
}
