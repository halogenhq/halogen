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

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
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

// ValidationAttribute names the field attribute in its validation messages,
// rather than by its label, as in "The post title field is required."
func (f *field[F]) ValidationAttribute(attribute string) F {
	f.attribute = attribute

	return f.self
}

// ValidationMessage replaces the message of the field's rules of kind, which
// may name the field as :attribute:
//
//	form.NewTextInput(&c.Name).Unique().ValidationMessage(form.RuleKindUnique, "Another section already has this :attribute.")
func (f *field[F]) ValidationMessage(kind RuleKind, message string) F {
	f.messages = maps.Clone(f.messages)
	if f.messages == nil {
		f.messages = map[string]string{}
	}
	f.messages[string(kind)] = message

	return f.self
}

// UniqueIn requires a value that no record of the model M holds in the
// column that column points to, ignoring the record that a record page
// edits, such as a sign-up's email among the users'. In a panel with
// tenants, it checks the request's tenant's records alone when a resource
// of the panel that tenants own keeps M's records, as that resource's own
// Unique does.
func (f *field[F]) UniqueIn[M, V any](column func(*M) *V) F {
	return f.UniqueInWhere(column, nil)
}

// UniqueInWhere limits UniqueIn to the records kept by scope.
func (f *field[F]) UniqueInWhere[M, V any](column func(*M) *V, scope func(*model.Builder[M]) *model.Builder[M]) F {
	f.columnRules = append(f.columnRules, func(*bind.Probe) (validation.Rule, error) {
		probe, p := bind.NewProbe[M]()
		field, err := probe.Resolve(column(p))
		if err != nil {
			return nil, err
		}
		unique := model.Unique[M](field.Column)
		if scope != nil {
			unique = unique.WhereGroup(scope)
		}
		return rule.Func(func(ctx context.Context, v validation.Field) error {
			record, _ := ctx.Value(bind.RecordOnPage{}).(*M)
			checked := unique
			if tenant, ok := bind.TenantUnique(ctx, reflect.TypeFor[M]()).(func(*model.Builder[M]) *model.Builder[M]); ok {
				checked = checked.WhereGroup(tenant)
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
func (f *field[F]) UniqueWhere[M any](scope func(query *model.Builder[M]) *model.Builder[M]) F {
	f.unique = true
	f.uniqueWhere = scope

	return f.self
}

// ExistsIn requires a value that some record of the model R holds in
// column, as Laravel's exists rule checks it in the database:
//
//	form.NewTextInput(&p.CategoryID).ExistsIn[models.Category]("id")
func (f *field[F]) ExistsIn[R any](column string) F {
	f.columnRules = append(f.columnRules, func(*bind.Probe) (validation.Rule, error) {
		return existsIn[R](column, nil)
	})

	return f.self
}

// ExistsInFunc requires a value that one of the records of the model R that
// scope keeps holds in column, a narrowing of R's query:
//
//	form.NewTextInput(&p.CategoryID).ExistsInFunc("id", func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
//		return query.WhereNull("archived_at")
//	})
func (f *field[F]) ExistsInFunc[R any](column string, scope func(query *model.Builder[R]) *model.Builder[R]) F {
	f.columnRules = append(f.columnRules, func(*bind.Probe) (validation.Rule, error) {
		return existsIn(column, scope)
	})

	return f.self
}

// existsIn returns the exists rule of R's column, narrowed by scope when it
// is set, or the problem of a column that R doesn't have.
func existsIn[R any](column string, scope func(query *model.Builder[R]) *model.Builder[R]) (exists validation.Rule, err error) {
	related := reflect.TypeFor[R]()
	if related.Kind() != reflect.Struct || !slices.ContainsFunc(db.Fields(related), func(field db.Field) bool { return field.Column == column }) {
		return nil, fmt.Errorf("%s has no %s column for its exists rule", related, column)
	}
	// Laravel for Go's rule panics on a type that is no model.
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
func (f *field[F]) RequiredIf[V any](other *V, value any) F {
	return f.addRequiredWhen(Field(other).Eq(value))
}

// RequiredUnless requires a value unless other's field holds value.
func (f *field[F]) RequiredUnless[V any](other *V, value any) F {
	return f.addRequiredWhen(Field(other).Eq(value).Not())
}

// RequiredWith requires a value while other's field is filled, as Laravel's
// required_with does.
func (f *field[F]) RequiredWith[V any](other *V) F {
	return f.addRequiredWhen(Field(other).Filled())
}

// RequiredWithout requires a value while other's field is blank, as
// Laravel's required_without does.
func (f *field[F]) RequiredWithout[V any](other *V) F {
	return f.addRequiredWhen(Field(other).Blank())
}

// RequiredIfAccepted requires a value while other's switch or checkbox is
// on, as Laravel's required_if_accepted does.
func (f *field[F]) RequiredIfAccepted(other *bool) F {
	return f.addRequiredWhen(Field(other).IsTrue())
}

// Prohibited requires the field to be left empty, as Laravel's prohibited
// does.
func (f *field[F]) Prohibited() F {
	f.rules = append(f.rules, otherRule{name: string(RuleKindProhibited), fails: func(field, _ validation.Field) bool {
		return !field.Empty()
	}})

	return f.self
}

// ProhibitedIf requires the field to be left empty while other's field holds
// value.
func (f *field[F]) ProhibitedIf[V any](other *V, value any) F {
	return f.ruleOver(other, string(RuleKindProhibitedIf), value, func(field, other validation.Field) bool {
		return !field.Empty() && sameValue(other.Value, value)
	})
}

// ProhibitedUnless requires the field to be left empty unless other's field
// holds value.
func (f *field[F]) ProhibitedUnless[V any](other *V, value any) F {
	return f.ruleOver(other, string(RuleKindProhibitedUnless), value, func(field, other validation.Field) bool {
		return !field.Empty() && !sameValue(other.Value, value)
	})
}

// Prohibits requires other's field to be left empty while this one is
// filled. Each call adds a field.
func (f *field[F]) Prohibits[V any](other *V) F {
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

// comparedWith adds the rule that compare gives over other's field, which
// setter names, once other resolves to a number's column.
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

// isNumber reports whether t, a column's type, holds a number: an integer,
// a float or a decimal, or a pointer to one.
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
func (f *field[F]) Same[V any](other *V) F {
	return f.ruleOver(other, string(RuleKindSame), nil, func(field, other validation.Field) bool {
		return !sameValue(field.Value, other.Value)
	})
}

// Different requires a value other than other's field's, which a blank
// other field leaves free.
func (f *field[F]) Different[V any](other *V) F {
	return f.ruleOver(other, string(RuleKindDifferent), nil, func(field, other validation.Field) bool {
		return other.Present && sameValue(field.Value, other.Value)
	})
}

// ruleOver adds the rule name, which fails as fails says over the field and
// other's field, once other resolves to its column.
func (f *field[F]) ruleOver(other any, name string, value any, fails func(field, other validation.Field) bool) F {
	f.columnRules = append(f.columnRules, func(probe *bind.Probe) (validation.Rule, error) {
		column, err := probe.Resolve(other)
		if err != nil {
			return nil, err
		}
		return otherRule{name: name, other: column.Column, value: value, fails: fails}, nil
	})

	return f.self
}

// otherRule is a rule of Laravel's over the field's value and the submitted
// value of another field, other, whose message names that field as :other.
type otherRule struct {
	name  string
	other string
	value any
	fails func(field, other validation.Field) bool
}

// Validate fails with the rule's name and its :other and :value.
func (r otherRule) Validate(_ context.Context, field validation.Field) error {
	other := field
	if r.other != "" {
		other = field.Other(r.other)
	}
	if !r.fails(field, other) {
		return nil
	}

	return &validation.Failure{Rule: r.name, Replace: map[string]string{"other": other.Label(), "value": valueText(r.value), "values": valueText(r.value)}}
}

// sameValue reports whether a submitted value is value, as their JSON is
// alike, or their text for a number or a flag sent as text.
func sameValue(submitted, value any) bool {
	if reflect.DeepEqual(submitted, value) {
		return true
	}
	if submitted == nil || value == nil {
		return false
	}

	return valueText(submitted) == valueText(value)
}

// valueText returns a value as a message shows it: text as it is, and any
// other value as its JSON.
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

// sentBoolean is rule.Boolean over the value that the request sent: Laravel
// for Go's rules read the value that its binder bound, which takes "on" and
// "yes" for true, so a boolean field would otherwise take a value that isn't
// one.
var sentBoolean validation.Rule = sentBooleanRule{}

type sentBooleanRule struct{}

func (sentBooleanRule) Validate(ctx context.Context, field validation.Field) error {
	if sent, ok := sentAt(field.Input(), field.Path); ok {
		field.Value = sent
	}

	return rule.Boolean.Validate(ctx, field)
}

// sentAt returns the value at path, such as speakers.1.confirmed, of the
// request's input.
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
