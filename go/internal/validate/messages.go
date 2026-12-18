package validate

import (
	"context"
	"reflect"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/messages"
)

// The key of core's catalog that words a framework rule's message, by the
// rule's name and, for a rule that counts, the kind of value, as
// conformance/vectors/validation-messages.json lists them.
var ruleKeys = map[string]string{
	"required":          "validation.required",
	"required_with":     "validation.required_with",
	"unique":            "validation.unique",
	"exists":            "validation.exists",
	"in":                "validation.in",
	"not_in":            "validation.not_in",
	"max.string":        "validation.max.string",
	"min.string":        "validation.min.string",
	"max.numeric":       "validation.max.numeric",
	"min.numeric":       "validation.min.numeric",
	"max.array":         "validation.max.array",
	"min.array":         "validation.min.array",
	"max.file":          "validation.max.file",
	"min.file":          "validation.min.file",
	"between.numeric":   "validation.between.numeric",
	"regex":             "validation.regex",
	"not_regex":         "validation.not_regex",
	"starts_with":       "validation.starts_with",
	"ends_with":         "validation.ends_with",
	"doesnt_start_with": "validation.doesnt_start_with",
	"doesnt_end_with":   "validation.doesnt_end_with",
	"ascii":             "validation.ascii",
	"alpha":             "validation.alpha",
	"alpha_num":         "validation.alpha_num",
	"alpha_dash":        "validation.alpha_dash",
	"email":             "validation.email",
	"url":               "validation.url",
	"uuid":              "validation.uuid",
	"ulid":              "validation.ulid",
	"ip":                "validation.ip",
	"ipv4":              "validation.ipv4",
	"ipv6":              "validation.ipv6",
	"mac_address":       "validation.mac_address",
	"json":              "validation.json",
	"hex_color":         "validation.hex_color",
	"numeric":           "validation.numeric",
	"integer":           "validation.integer",
	"multiple_of":       "validation.multiple_of",
	"digits":            "validation.digits",
	"gt.numeric":        "validation.gt.numeric",
	"gte.numeric":       "validation.gte.numeric",
	"lt.numeric":        "validation.lt.numeric",
	"lte.numeric":       "validation.lte.numeric",
	"date":              "validation.date",
	"after":             "validation.after",
	"after_or_equal":    "validation.after_or_equal",
	"before":            "validation.before",
	"before_or_equal":   "validation.before_or_equal",
	"accepted":          "validation.accepted",
	"declined":          "validation.declined",
	"prohibited":        "validation.prohibited",
	"prohibited_if":     "validation.prohibited_if",
	"prohibited_unless": "validation.prohibited_unless",
	"prohibits":         "validation.prohibits",
	"confirmed":         "validation.confirmed",
	"same":              "validation.same",
	"different":         "validation.different",
	"distinct":          "validation.distinct",
	"image":             "validation.image",
	"mimes":             "validation.mimes",
	"string":            "validation.string",
	"list":              "validation.list",
	"date_format":       "validation.date_format",
	"boolean":           "validation.boolean",
	"file":              "validation.file",
	"extensions":        "validation.extensions",
	"current_password":  "validation.current_password",
	"password.letters":  "validation.password.letters",
	"password.mixed":    "validation.password.mixed",
	"password.numbers":  "validation.password.numbers",
	"password.symbols":  "validation.password.symbols",
}

// frameworkMessage returns the message of the framework's rule that failed
// on field, in the locale of ctx, or "" for a rule that core's catalog
// doesn't word.
func frameworkMessage(ctx context.Context, rule string, field validation.Field) string {
	key, ok := ruleKeys[rule+"."+kindOf(field)]
	if !ok {
		key, ok = ruleKeys[rule]
	}
	if !ok {
		return ""
	}

	return messages.Message(ctx, key)
}

// mismatched returns the message of a value that a field of type t doesn't
// take, by the rule that Laravel's binder names for the type, in the locale
// of ctx, or "" for a type whose message core's catalog doesn't word.
func mismatched(ctx context.Context, t reflect.Type) string {
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	var key string
	switch {
	case t == reflect.TypeFor[time.Time]() || t == reflect.TypeFor[date.Date]():
		key = "validation.date"
	case t.Kind() == reflect.String:
		key = "validation.string"
	case t.Kind() == reflect.Bool:
		key = "validation.boolean"
	case t.Kind() >= reflect.Int && t.Kind() <= reflect.Uint64:
		key = "validation.integer"
	case t.Kind() == reflect.Float32 || t.Kind() == reflect.Float64:
		key = "validation.numeric"
	default:
		return ""
	}

	return messages.Message(ctx, key)
}

// As the framework words a counting rule by the value's kind.
func kindOf(field validation.Field) string {
	switch field.Kind() {
	case validation.Number:
		return "numeric"
	case validation.List:
		return "array"
	case validation.Upload:
		return "file"
	default:
		return "string"
	}
}
