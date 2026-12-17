package schema

import (
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"strconv"
	"strings"
	"unicode"
)

// InLocale returns values as an expression reads them in a form with translatable fields: the
// value of each of translatable, a map from content locale to value, is the one that it holds in
// locale, the form's first content locale, or nil without one, in the browser and on the server
// alike.
func InLocale(values map[string]any, translatable []string, locale string) map[string]any {
	read := make(map[string]any, len(values))
	for name, value := range values {
		read[name] = value
	}
	for _, name := range translatable {
		value, ok := read[name]
		if !ok {
			continue
		}
		translations, _ := value.(map[string]any)
		read[name] = translations[locale]
	}

	return read
}

// Evaluate reports whether the expression holds over values, the form's values by field name, as
// encoding/json decodes them into an any: a missing name reads as null. It agrees with the
// browser's evaluator on every case of conformance/vectors/expr-cases.json.
func (e Expr) Evaluate(values map[string]any) bool {
	read := func(field *string) any {
		if field == nil {
			return nil
		}

		return values[*field]
	}
	switch e.Op {
	case ExprOpIsTrue:
		return read(e.Field) == true
	case ExprOpEq:
		return equals(read(e.Field), decoded(e.Value))
	case ExprOpIsIn:
		items, ok := read(e.Field).([]any)
		if !ok {
			items = []any{read(e.Field)}
		}
		for _, item := range items {
			for _, candidate := range e.Values {
				if equals(item, decoded(candidate)) {
					return true
				}
			}
		}

		return false
	case ExprOpFilled:
		return isFilled(read(e.Field))
	case ExprOpGt, ExprOpGte, ExprOpLt, ExprOpLte:
		if e.Than == nil {
			return false
		}
		than := decoded(e.Than.Value)
		if e.Than.Field != nil {
			than = read(e.Than.Field)
		}
		order, ok := compare(read(e.Field), than)
		if !ok {
			return false
		}
		switch e.Op {
		case ExprOpGt:
			return order > 0
		case ExprOpGte:
			return order >= 0
		case ExprOpLt:
			return order < 0
		default:
			return order <= 0
		}
	case ExprOpContains, ExprOpStartsWith:
		text, ok := read(e.Field).(string)
		part, isText := decoded(e.Value).(string)
		if !ok || !isText {
			return false
		}
		if e.Op == ExprOpContains {
			return strings.Contains(text, part)
		}

		return strings.HasPrefix(text, part)
	case ExprOpCountGt:
		items, ok := read(e.Field).([]any)

		return ok && e.Count != nil && int64(len(items)) > *e.Count
	case ExprOpAnd:
		for _, expr := range e.Exprs {
			if !expr.Evaluate(values) {
				return false
			}
		}

		return true
	case ExprOpOr:
		for _, expr := range e.Exprs {
			if expr.Evaluate(values) {
				return true
			}
		}

		return false
	case ExprOpNot:
		return e.Expr != nil && !e.Expr.Evaluate(values)
	}

	return false
}

func decoded(value jsontext.Value) any {
	var out any
	if len(value) > 0 {
		_ = json.Unmarshal(value, &out)
	}

	return out
}

// Numbers are equal by value, and to the text that writes them in plain decimal.
func equals(a, b any) bool {
	switch a := a.(type) {
	case float64:
		switch b := b.(type) {
		case float64:
			return a == b
		case string:
			n, ok := decimal(b)
			return ok && n == a
		}
	case string:
		if b, ok := b.(float64); ok {
			n, isDecimal := decimal(a)
			return isDecimal && n == b
		}
	case []any:
		b, ok := b.([]any)
		if !ok || len(a) != len(b) {
			return false
		}
		for i := range a {
			if !equals(a[i], b[i]) {
				return false
			}
		}

		return true
	case map[string]any:
		b, ok := b.(map[string]any)
		if !ok || len(a) != len(b) {
			return false
		}
		for key, value := range a {
			other, ok := b[key]
			if !ok || !equals(value, other) {
				return false
			}
		}

		return true
	}

	return reflect.DeepEqual(a, b)
}

func compare(a, b any) (int, bool) {
	x, isNumber := number(a)
	y, alsoNumber := number(b)
	if isNumber && alsoNumber {
		return cmp.Compare(x, y), true
	}
	x2, isDate := dateTime(a)
	y2, alsoDate := dateTime(b)
	if isDate && alsoDate {
		return strings.Compare(x2, y2), true
	}

	return 0, false
}

func number(value any) (float64, bool) {
	switch value := value.(type) {
	case float64:
		return value, true
	case string:
		return decimal(value)
	}

	return 0, false
}

func decimal(text string) (float64, bool) {
	digits := func(part string) bool {
		return part != "" && strings.IndexFunc(part, func(r rune) bool { return r < '0' || r > '9' }) < 0
	}
	unsigned := strings.TrimPrefix(text, "-")
	whole, fraction, hasFraction := strings.Cut(unsigned, ".")
	if !digits(whole) || (hasFraction && !digits(fraction)) {
		return 0, false
	}
	n, err := strconv.ParseFloat(text, 64)

	return n, err == nil
}

// The text orders as the dates and times do, and a date alone is its midnight.
func dateTime(value any) (string, bool) {
	text, ok := value.(string)
	if !ok {
		return "", false
	}
	shape := func(part string) string {
		return strings.Map(func(r rune) rune {
			if r >= '0' && r <= '9' {
				return '0'
			}
			return r
		}, part)
	}
	date, clock, hasTime := strings.Cut(text, "T")
	if !hasTime {
		clock = "00:00"
	}
	clock = strings.TrimSuffix(clock, "Z")
	fraction := ""
	if whole, digits, ok := strings.Cut(clock, "."); ok {
		if shape(whole) != "00:00:00" || len(digits) < 1 || len(digits) > 9 || shape(digits) != strings.Repeat("0", len(digits)) {
			return "", false
		}
		clock, fraction = whole, digits
	} else {
		switch shape(clock) {
		case "00:00":
			clock += ":00"
		case "00:00:00":
		default:
			return "", false
		}
	}
	if shape(date) != "0000-00-00" {
		return "", false
	}

	return date + "T" + clock + "." + fraction + strings.Repeat("0", 9-len(fraction)), true
}

// Blank text is Unicode's White_Space alone, as the browser's evaluator trims it.
func isFilled(value any) bool {
	switch value := value.(type) {
	case nil:
		return false
	case string:
		return strings.TrimFunc(value, unicode.IsSpace) != ""
	case []any:
		return len(value) > 0
	case map[string]any:
		return len(value) > 0
	}

	return true
}
