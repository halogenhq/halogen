package bind

import (
	"reflect"
	"strings"
)

// JSONValue returns the type that t, Laravel Go's db.JSON over a Go type,
// wraps, and whether t is one.
func JSONValue(t reflect.Type) (reflect.Type, bool) {
	if t.Kind() != reflect.Struct || t.PkgPath() != "go.laravel.com/db" || !strings.HasPrefix(t.Name(), "JSON[") {
		return nil, false
	}
	value, ok := t.FieldByName("V")
	if !ok {
		return nil, false
	}

	return value.Type, true
}

// ValueType returns the type of the value that a column of type t holds:
// without the pointer of a nullable column and without db.JSON.
func ValueType(t reflect.Type) reflect.Type {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if inner, ok := JSONValue(t); ok {
		return inner
	}

	return t
}

// IsList reports whether a column of type t holds a list, such as a
// []string or a db.JSON[[]string].
func IsList(t reflect.Type) bool {
	kind := ValueType(t).Kind()

	return kind == reflect.Slice || kind == reflect.Array
}

// IsNames reports whether a column of type t holds the names of a list of
// files by their paths.
func IsNames(t reflect.Type) bool {
	t = ValueType(t)
	if inner, ok := JSONValue(t); ok {
		t = inner
	}

	return t.Kind() == reflect.Map && t.Key().Kind() == reflect.String && t.Elem().Kind() == reflect.String
}

// IsCode reports whether a column of type t holds codes of a standard, such
// as a country's: text or a list of it.
func IsCode(t reflect.Type) bool {
	t = ValueType(t)
	if IsList(t) {
		t = ValueType(t.Elem())
	}

	return t.Kind() == reflect.String
}
