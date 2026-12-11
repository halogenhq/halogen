package form

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"

	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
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

// OneOf allows only one of values, as Laravel's in rule does. A Select
// checks its options without it.
func (t *TextInput) OneOf(values ...string) *TextInput {
	t.textRules = append(t.textRules, rule.In(values...))

	return t
}

// NotOneOf rejects each of values, as Laravel's not_in rule does.
func (t *TextInput) NotOneOf(values ...string) *TextInput {
	t.textRules = append(t.textRules, rule.NotIn(values...))

	return t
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
