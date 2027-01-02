// Package signature finds the methods of a host's type that have an optional
// method's name and not its signature, which the compiler accepts and Halogen
// can't call.
package signature

import (
	"context"
	"fmt"
	"reflect"
	"slices"
	"strings"
)

// Mismatch returns what is wrong with the method of value that has the name
// of want, the optional method that the interface I declares, as in "an
// Install method that the panel can't call: give it the signature
// Install(app *laravel.Registrar) error", or "" when it has none or fits.
func Mismatch[I any](value any, want string) string {
	name, _, _ := strings.Cut(want, "(")
	of, optional := reflect.TypeOf(value), reflect.TypeFor[I]()
	if of == nil || of.Implements(optional) {
		return ""
	}
	method, ok := of.MethodByName(name)
	if !ok {
		return ""
	}
	// An interface of two methods may lack the other one alone.
	if declared, _ := optional.MethodByName(name); slices.Equal(parts(method.Type)[1:], parts(declared.Type)) {
		return ""
	}
	article := "a"
	if strings.ContainsRune("AEIOU", rune(name[0])) {
		article = "an"
	}

	return fmt.Sprintf("%s %s method that the panel can't call: give it the signature %s", article, name, want)
}

// MismatchOfShared is Mismatch for a name that a method of the host's own may
// have as well, such as Version, whose types tell the two apart: it holds
// only for a method that takes or returns a type of the optional one's.
func MismatchOfShared[I any](value any, want string) string {
	problem := Mismatch[I](value, want)
	if problem == "" {
		return ""
	}
	name, _, _ := strings.Cut(want, "(")
	method, _ := reflect.TypeOf(value).MethodByName(name)
	declared, _ := reflect.TypeFor[I]().MethodByName(name)
	told := kinds(parts(declared.Type))
	if slices.ContainsFunc(kinds(parts(method.Type)[1:]), func(kind reflect.Type) bool { return slices.Contains(told, kind) }) {
		return problem
	}

	return ""
}

func parts(method reflect.Type) []reflect.Type {
	types := slices.Collect(method.Ins())

	return slices.AppendSeq(types, method.Outs())
}

// The types that tell a method by what it works on, without their pointers and slices.
func kinds(types []reflect.Type) []reflect.Type {
	var told []reflect.Type
	for _, kind := range types {
		for kind.Kind() == reflect.Pointer || kind.Kind() == reflect.Slice {
			kind = kind.Elem()
		}
		if kind.PkgPath() != "" && kind != reflect.TypeFor[context.Context]() {
			told = append(told, kind)
		}
	}

	return told
}
