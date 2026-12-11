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

// decoded returns value as encoding/json decodes it into an any, or nil for none.
func decoded(value jsontext.Value) any {
	var out any
	if len(value) > 0 {
		_ = json.Unmarshal(value, &out)
	}

	return out
}

// equals reports whether a and b are equal: numbers by value, a number and text that writes it in
// plain decimal, and lists and objects item by item.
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

// compare returns how a orders against b: as numbers when both are, as dates and times when both
// are, and otherwise not at all.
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

// number returns a number, or text that writes one in plain decimal, as a float64.
func number(value any) (float64, bool) {
	switch value := value.(type) {
	case float64:
		return value, true
	case string:
		return decimal(value)
	}

	return 0, false
}

// decimal returns the number that text writes in plain decimal, -?[0-9]+(\.[0-9]+)?.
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

// dateTime returns text written as YYYY-MM-DD, or YYYY-MM-DDTHH:MM, then :SS and then . and 1 to 9
// digits optionally, then Z optionally, as YYYY-MM-DDTHH:MM:SS.fffffffff, which orders as the dates
// and times do. A date alone is its midnight.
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

// isFilled reports whether value is neither null, nor blank text, nor an empty list or object. Blank
// text is Unicode's White_Space alone, as the browser's evaluator trims it.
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
