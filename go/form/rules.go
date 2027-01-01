package form

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"strconv"
	"strings"

	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// RuleKind is a kind of validation rule, by the name that Laravel gives it,
// whose message a field's ValidationMessage replaces.
type RuleKind string

// The kinds of the rules that the fields add. A length, a number and a list
// share their bounds' names, as Laravel's max and min rules do.
const (
	RuleKindRequired         RuleKind = "required"
	RuleKindUnique           RuleKind = "unique"
	RuleKindExists           RuleKind = "exists"
	RuleKindMaxLength        RuleKind = "max"
	RuleKindMinLength        RuleKind = "min"
	RuleKindMaxValue         RuleKind = "max"
	RuleKindMinValue         RuleKind = "min"
	RuleKindMaxItems         RuleKind = "max"
	RuleKindMinItems         RuleKind = "min"
	RuleKindRegex            RuleKind = "regex"
	RuleKindAlpha            RuleKind = "alpha"
	RuleKindAlphaNum         RuleKind = "alpha_num"
	RuleKindAlphaDash        RuleKind = "alpha_dash"
	RuleKindASCII            RuleKind = "ascii"
	RuleKindNotRegex         RuleKind = "not_regex"
	RuleKindStartsWith       RuleKind = "starts_with"
	RuleKindEndsWith         RuleKind = "ends_with"
	RuleKindDoesntStartWith  RuleKind = "doesnt_start_with"
	RuleKindDoesntEndWith    RuleKind = "doesnt_end_with"
	RuleKindUUID             RuleKind = "uuid"
	RuleKindULID             RuleKind = "ulid"
	RuleKindMACAddress       RuleKind = "mac_address"
	RuleKindIP               RuleKind = "ip"
	RuleKindIPv4             RuleKind = "ipv4"
	RuleKindIPv6             RuleKind = "ipv6"
	RuleKindJSON             RuleKind = "json"
	RuleKindHexColor         RuleKind = "hex_color"
	RuleKindColor            RuleKind = "color"
	RuleKindEmail            RuleKind = "email"
	RuleKindURL              RuleKind = "url"
	RuleKindNumeric          RuleKind = "numeric"
	RuleKindInteger          RuleKind = "integer"
	RuleKindOneOf            RuleKind = "in"
	RuleKindNotOneOf         RuleKind = "not_in"
	RuleKindConfirmed        RuleKind = "confirmed"
	RuleKindSame             RuleKind = "same"
	RuleKindDifferent        RuleKind = "different"
	RuleKindAccepted         RuleKind = "accepted"
	RuleKindDeclined         RuleKind = "declined"
	RuleKindProhibited       RuleKind = "prohibited"
	RuleKindProhibitedIf     RuleKind = "prohibited_if"
	RuleKindProhibitedUnless RuleKind = "prohibited_unless"
	RuleKindProhibits        RuleKind = "prohibits"
	RuleKindMultipleOf       RuleKind = "multiple_of"
	RuleKindGT               RuleKind = "gt"
	RuleKindGTE              RuleKind = "gte"
	RuleKindLT               RuleKind = "lt"
	RuleKindLTE              RuleKind = "lte"
	RuleKindAfter            RuleKind = "after"
	RuleKindAfterOrEqual     RuleKind = "after_or_equal"
	RuleKindBefore           RuleKind = "before"
	RuleKindBeforeOrEqual    RuleKind = "before_or_equal"
	RuleKindAfterDate        RuleKind = "after_date"
	RuleKindBeforeDate       RuleKind = "before_date"
	RuleKindCurrentPassword  RuleKind = "current_password"
)

// ValidationAttribute names the field attribute, in its validation messages,
// rather than by its label, as in "The post title field is required."
func (f *field[Self]) ValidationAttribute[T i18n.Words](attribute T) Self {
	f.attribute = new(i18n.LabelOf(attribute))

	return f.self
}

// ValidationMessage replaces the message of the field's rules of kind with message, which may name the field as
// :attribute:
//
//	form.NewTextInput(&c.Name).Unique().ValidationMessage(form.RuleKindUnique, "Another section already has this :attribute.")
func (f *field[Self]) ValidationMessage[T i18n.Words](kind RuleKind, message T) Self {
	f.messages = maps.Clone(f.messages)
	if f.messages == nil {
		f.messages = map[string]i18n.Label{}
	}
	f.messages[string(kind)] = i18n.LabelOf(message)

	return f.self
}

// UniqueIn requires a value that no record of the model M holds in the
// column that column points to, ignoring the record that a record page
// edits, such as a sign-up's email among the users'. In a panel with
// tenants, it checks the request's tenant's records alone when a resource
// of the panel that tenants own keeps M's records, as that resource's own
// Unique does.
func (f *field[Self]) UniqueIn[M, V any](column func(*M) *V) Self {
	return f.UniqueInWhere(column, nil)
}

// UniqueInWhere limits UniqueIn to the records kept by scope.
func (f *field[Self]) UniqueInWhere[M, V any](column func(*M) *V, scope func(*model.Builder[M]) *model.Builder[M]) Self {
	f.columnRules = append(f.columnRules, func(*bind.Probe) (validation.Rule, error) {
		name, err := bind.ColumnBy(column)
		if err != nil {
			return nil, err
		}
		unique := model.Unique[M](name)
		if scope != nil {
			unique = unique.WhereGroup(scope)
		}
		return rule.Func(func(ctx context.Context, v validation.Field) error {
			record, _ := ctx.Value(bind.RecordOnPage{}).(*M)
			checked := unique
			if tenant := bind.TenantUnique(ctx, reflect.TypeFor[M]()); tenant != nil {
				checked = checked.WhereGroup(func(query *model.Builder[M]) *model.Builder[M] { return rows.Builder[M](tenant(rows.Of(query))) })
			}
			return checked.Ignore(record).Validate(ctx, v)
		}), nil
	})
	return f.self
}

// UniqueWhere requires a value that no other record holds among the rows
// that scope keeps, a narrowing of the query of the resource's model M, as
// in the sections whose parent is none:
//
//	form.NewTextInput(&c.Name).UniqueWhere(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
//		return query.WhereNull("parent_id")
//	})
func (f *field[Self]) UniqueWhere[M any](scope func(query *model.Builder[M]) *model.Builder[M]) Self {
	f.unique = true
	f.uniqueWhere, f.uniqueIn = rows.Narrowed(scope), reflect.TypeFor[M]()

	return f.self
}

// ExistsIn requires a value that a record of R holds in column.
func (f *field[Self]) ExistsIn[R, V any](column func(*R) *V) Self {
	return f.ExistsInWhere(column, nil)
}

// ExistsInWhere limits ExistsIn to the records kept by scope.
func (f *field[Self]) ExistsInWhere[R, V any](column func(*R) *V, scope func(*model.Builder[R]) *model.Builder[R]) Self {
	f.columnRules = append(f.columnRules, func(*bind.Probe) (validation.Rule, error) {
		name, err := bind.ColumnBy(column)
		if err != nil {
			return nil, err
		}
		return existsIn(name, scope)
	})
	return f.self
}

func existsIn[R any](column string, scope func(*model.Builder[R]) *model.Builder[R]) (exists validation.Rule, err error) {
	related := reflect.TypeFor[R]()
	// Laravel Go's rule panics on a type that is no model.
	defer func() {
		if recovered := recover(); recovered != nil {
			exists, err = nil, fmt.Errorf("its exists rule over %s: %v", related, recovered)
		}
	}()
	found := model.Exists[R](column)
	if scope != nil {
		found = found.WhereGroup(scope)
	}

	return found, nil
}

// RequiredIf requires a value while other's field holds value, as
// RequiredWhen(form.Field(other).Eq(value)) does, in the browser and on the
// server. Any of the field's RequiredIf, RequiredUnless, RequiredWith,
// RequiredWithout and RequiredIfAccepted requires it.
func (f *field[Self]) RequiredIf[V any](other *V, value any) Self {
	return f.addRequiredWhen(Field(other).Eq(value))
}

// RequiredUnless requires a value unless other's field holds value.
func (f *field[Self]) RequiredUnless[V any](other *V, value any) Self {
	return f.addRequiredWhen(Field(other).Eq(value).Not())
}

// RequiredWith requires a value while other's field is filled, as Laravel's
// required_with does.
func (f *field[Self]) RequiredWith[V any](other *V) Self {
	return f.addRequiredWhen(Field(other).Filled())
}

// RequiredWithout requires a value while other's field is blank, as
// Laravel's required_without does.
func (f *field[Self]) RequiredWithout[V any](other *V) Self {
	return f.addRequiredWhen(Field(other).Blank())
}

// RequiredIfAccepted requires a value while other's switch or checkbox is
// on, as Laravel's required_if_accepted does.
func (f *field[Self]) RequiredIfAccepted(other *bool) Self {
	return f.addRequiredWhen(Field(other).IsTrue())
}

// Prohibited requires the field to be left empty, as Laravel's prohibited
// does.
func (f *field[Self]) Prohibited() Self {
	f.rules = append(f.rules, rule.Prohibited)

	return f.self
}

// ProhibitedIf requires the field to be left empty while other's field holds
// value.
func (f *field[Self]) ProhibitedIf[V any](other *V, value any) Self {
	return f.ruleOver(other, string(RuleKindProhibitedIf), value, func(field, other validation.Field) bool {
		return !field.Empty() && sameValue(other.Value, value)
	})
}

// ProhibitedUnless requires the field to be left empty unless other's field
// holds value.
func (f *field[Self]) ProhibitedUnless[V any](other *V, value any) Self {
	return f.ruleOver(other, string(RuleKindProhibitedUnless), value, func(field, other validation.Field) bool {
		return !field.Empty() && !sameValue(other.Value, value)
	})
}

// Prohibits requires other's field to be left empty while this one is
// filled. Each call adds a field.
func (f *field[Self]) Prohibits[V any](other *V) Self {
	return f.ruleOver(other, string(RuleKindProhibits), nil, func(field, other validation.Field) bool {
		return !field.Empty() && !other.Empty()
	})
}

// MultipleOf requires a number that is a multiple of n, which the input's
// arrows then step by unless Step sets another interval.
func (t *TextInput) MultipleOf[N rule.Number](n N) *TextInput {
	t.checks = append(t.checks, rule.MultipleOf(n))
	if t.step == nil {
		t.step = new(float64(n))
	}
	t.numbersOnly = append(t.numbersOnly, "MultipleOf")

	return t
}

// GT requires a number greater than other's field's, a number's column of
// the same form:
//
//	form.NewTextInput(&p.Price).GT(&p.Cost)
func (t *TextInput) GT[V any](other *V) *TextInput {
	return t.comparedWith(other, "GT", rule.GT[V])
}

// GTE requires a number greater than or equal to other's field's.
func (t *TextInput) GTE[V any](other *V) *TextInput {
	return t.comparedWith(other, "GTE", rule.GTE[V])
}

// LT requires a number less than other's field's.
func (t *TextInput) LT[V any](other *V) *TextInput {
	return t.comparedWith(other, "LT", rule.LT[V])
}

// LTE requires a number less than or equal to other's field's.
func (t *TextInput) LTE[V any](other *V) *TextInput {
	return t.comparedWith(other, "LTE", rule.LTE[V])
}

func (t *TextInput) comparedWith[V any](other *V, setter string, compare func(other *V) rule.Check) *TextInput {
	t.numbersOnly = append(t.numbersOnly, setter)
	t.columnRules = append(t.columnRules, func(probe *bind.Probe) (validation.Rule, error) {
		column, err := probe.Resolve(other)
		if err != nil {
			return nil, err
		}
		if !isNumber(column.Type) {
			return nil, fmt.Errorf("%s compares it with the %s column, which isn't a number", setter, column.Column)
		}
		return compare(other).ResolveField(func(any) string { return column.Column }), nil
	})

	return t
}

// CurrentPassword takes the current password of the user who saves the
// form, which the panel checks against their hash once the input is valid,
// five tries a minute, and never writes. It needs Password, and fills the
// browser's current password.
func (t *TextInput) CurrentPassword() *TextInput {
	t.currentPassword = true
	t.autocomplete = schema.AutocompleteCurrentPassword

	return t
}

func isNumber(t reflect.Type) bool {
	switch valueType(t).Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64,
		reflect.Float32, reflect.Float64:
		return true
	}

	return valueType(t) == reflect.TypeFor[numeric.Decimal]()
}

// Same requires the value of other's field.
func (f *field[Self]) Same[V any](other *V) Self {
	return f.comparedTo(other, RuleKindSame, rule.Same(other), func(order int) bool { return order == 0 })
}

// Different requires a value other than other's field's, which a blank
// other field leaves free.
func (f *field[Self]) Different[V any](other *V) Self {
	return f.comparedTo(other, RuleKindDifferent, rule.Different(other), func(order int) bool { return order != 0 })
}

func (f *field[Self]) comparedTo(other any, kind RuleKind, compare rule.Check, passes func(order int) bool) Self {
	f.columnRules = append(f.columnRules, func(probe *bind.Probe) (validation.Rule, error) {
		column, err := probe.Resolve(other)
		if err != nil {
			return nil, err
		}
		return besideRule{kind: kind, other: column.Column, rule: compare.ResolveField(func(any) string { return column.Column }), passes: passes}, nil
	})

	return f.self
}

// besideRule is the framework's rule over another field, or over the days of
// moments where either field shows its day alone: a stored moment may have a
// time behind its day.
type besideRule struct {
	kind           RuleKind
	other          string
	rule           validation.Rule
	passes         func(order int) bool
	isDay, isOther bool
}

// Validate fails with the framework's rule, or with its name for two days.
func (r besideRule) Validate(ctx context.Context, field validation.Field) error {
	other := field.Other(r.other)
	own, isMoment := comparedMoment(field.Value, r.isDay)
	beside, isBeside := comparedMoment(other.Value, r.isOther)
	if !r.isDay && !r.isOther || !isMoment || !isBeside {
		return r.rule.Validate(ctx, field)
	}
	if r.passes(own.Compare(beside)) {
		return nil
	}

	return &validation.Failure{Rule: string(r.kind), Replace: map[string]string{"date": other.Label(), "other": other.Label()}}
}

// Implicit reports whether the framework's rule runs on an empty value.
func (r besideRule) Implicit() bool {
	implicit, ok := r.rule.(interface{ Implicit() bool })

	return ok && implicit.Implicit()
}

// tellDays tells each rule over another field of inputs which of the two
// shows its day alone.
func tellDays(inputs []bind.Input) {
	days := map[string]bool{}
	for _, input := range inputs {
		days[input.Field.Column] = days[input.Field.Column] || input.Day
	}
	for i, input := range inputs {
		for at, rule := range input.Rules {
			if beside, ok := rule.(besideRule); ok {
				beside.isDay, beside.isOther = input.Day, days[beside.other]
				inputs[i].Rules[at] = beside
			}
		}
	}
}

func (f *field[Self]) ruleOver(other any, name string, value any, fails func(field, other validation.Field) bool) Self {
	f.columnRules = append(f.columnRules, func(probe *bind.Probe) (validation.Rule, error) {
		column, err := probe.Resolve(other)
		if err != nil {
			return nil, err
		}
		return otherRule{name: name, other: column.Column, value: value, fails: fails}, nil
	})

	return f.self
}

type otherRule struct {
	name  string
	other string
	value any
	fails func(field, other validation.Field) bool
}

// Validate fails with the rule's name and its :other and :value.
func (r otherRule) Validate(_ context.Context, field validation.Field) error {
	other := field.Other(r.other)
	if !r.fails(field, other) {
		return nil
	}

	return &validation.Failure{Rule: r.name, Replace: map[string]string{"other": other.Label(), "value": valueText(r.value), "values": valueText(r.value)}}
}

func sameValue(submitted, value any) bool {
	if reflect.DeepEqual(submitted, value) {
		return true
	}
	if submitted == nil || value == nil {
		return false
	}

	return valueText(submitted) == valueText(value)
}

func valueText(value any) string {
	if text, ok := value.(string); ok {
		return text
	}
	if value == nil {
		return ""
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return fmt.Sprint(value)
	}

	return string(encoded)
}

// Laravel Go's rules read the value that its binder bound, which takes "on" and "yes" for true.
var sentBoolean validation.Rule = sentBooleanRule{}

type sentBooleanRule struct{}

func (sentBooleanRule) Validate(ctx context.Context, field validation.Field) error {
	if sent, ok := sentAt(field.Input(), field.Path); ok {
		field.Value = sent
	}

	return rule.Boolean.Validate(ctx, field)
}

func sentAt(input map[string]any, path string) (any, bool) {
	var node any = input
	for segment := range strings.SplitSeq(path, ".") {
		switch parent := node.(type) {
		case map[string]any:
			child, ok := parent[segment]
			if !ok {
				return nil, false
			}
			node = child
		case []any:
			index, err := strconv.Atoi(segment)
			if err != nil || index < 0 || index >= len(parent) {
				return nil, false
			}
			node = parent[index]
		default:
			return nil, false
		}
	}

	return node, true
}
