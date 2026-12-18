package names

import (
	"strings"
	"unicode"
	"unicode/utf8"
)

// Ability returns the name of the ability that a function decides, from the
// name that the runtime gives the function, or "" for an anonymous one,
// which no grant can hold: Owner::method, where the owner is the type whose
// method it is, in upper camel case with an initialism as one word, or the
// package of a function, and the method is in snake case. Both
// demo/policies.(*APIKeyPolicy).ViewFee-fm and demo/policies.APIKeyPolicy.ViewFee
// are ApiKeyPolicy::view_fee, and demo/policies.ViewFee is
// policies::view_fee.
func Ability(function string) string {
	segments := segmentsOf(function)
	if len(segments) < 2 {
		return ""
	}
	owner := segments[len(segments)-2]
	if len(segments) > 2 {
		owner = UpperCamel(owner)
	}

	return Method(owner, segments[len(segments)-1])
}

// Owner returns the type whose method a function is, from the name that the
// runtime gives the function, in upper camel case, or "" for a function of a
// package and an anonymous one: PostPolicy for
// demo/policies.PostPolicy.ViewAny-fm.
func Owner(function string) string {
	if segments := segmentsOf(function); len(segments) > 2 {
		return UpperCamel(segments[len(segments)-2])
	}

	return ""
}

// Function returns a function's name as Go writes it, from the name that
// the runtime gives it: its package's name, the type of a method and the
// function, without type arguments, such as policies.PostPolicy.ViewAny for
// demo/policies.(*PostPolicy).ViewAny-fm.
func Function(function string) string {
	function = withoutTypeArguments(function)
	function = function[strings.LastIndexByte(function, '/')+1:]
	function = strings.TrimSuffix(function, "-fm")

	return strings.NewReplacer("(*", "", ")", "").Replace(function)
}

// The package, the type of a method and the function, none for an anonymous function.
func segmentsOf(function string) []string {
	segments := strings.Split(Function(function), ".")
	if anonymous(segments) {
		return nil
	}

	return segments
}

// Method returns the name of the ability that owner's method decides, such
// as Publish::authorize for an action's Authorize.
func Method(owner, method string) string {
	return owner + "::" + strings.Join(Words(method), "_")
}

// UpperCamel returns a declared name as its [Words], each with a capital
// first: APIKeyPolicy is ApiKeyPolicy.
func UpperCamel(name string) string {
	var camel strings.Builder
	for _, word := range Words(name) {
		first, size := utf8.DecodeRuneInString(word)
		camel.WriteRune(unicode.ToUpper(first))
		camel.WriteString(word[size:])
	}

	return camel.String()
}

func withoutTypeArguments(function string) string {
	var kept strings.Builder
	depth := 0
	for _, c := range function {
		switch {
		case c == '[':
			depth++
		case c == ']' && depth > 0:
			depth--
		case depth == 0:
			kept.WriteRune(c)
		}
	}

	return kept.String()
}

// The runtime names a function literal funcN, a literal inside one N, and the bodies of range loops and the wrappers
// of go and defer statements after them, all under the function that holds them.
func anonymous(segments []string) bool {
	for _, segment := range segments {
		if segment == "" || strings.Contains(segment, "-") || strings.IndexFunc(segment, unicode.IsDigit) == 0 {
			return true
		}
		for _, prefix := range []string{"func", "gowrap", "deferwrap"} {
			if rest, ok := strings.CutPrefix(segment, prefix); ok && rest != "" && strings.Trim(rest, "0123456789") == "" {
				return true
			}
		}
	}

	return false
}
