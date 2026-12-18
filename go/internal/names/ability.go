package names

import (
	"errors"
	"strings"
	"unicode"
	"unicode/utf8"
)

// The reasons that an ability's declaration names nothing, as
// conformance/vectors/ability-names.json gives them.
var (
	errNoOwner     = errors.New("no owner")
	errNoMethod    = errors.New("no method")
	errOwner       = errors.New("the owner isn't an identifier")
	errSnakeMethod = errors.New("the method isn't in snake case")
)

// Ability returns the name of the ability that declares owner and method,
// Owner::method, such as PostPolicy::view_fee, or the reason that they name
// nothing. The owner is an ASCII letter, then ASCII letters, digits and
// underscores, and the method a lowercase ASCII letter, then lowercase ASCII
// letters, digits and underscores.
func Ability(owner, method string) (string, error) {
	switch {
	case owner == "":
		return "", errNoOwner
	case method == "":
		return "", errNoMethod
	case !isIdentifier(owner):
		return "", errOwner
	case !isSnake(method):
		return "", errSnakeMethod
	}

	return owner + "::" + method, nil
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

func isIdentifier(owner string) bool {
	for i, b := range []byte(owner) {
		if !isLetter(b) && (i == 0 || !isDigit(b) && b != '_') {
			return false
		}
	}

	return true
}

func isSnake(method string) bool {
	for i, b := range []byte(method) {
		if !isLower(b) && (i == 0 || !isDigit(b) && b != '_') {
			return false
		}
	}

	return true
}

func isLetter(b byte) bool { return isLower(b) || 'A' <= b && b <= 'Z' }
func isLower(b byte) bool  { return 'a' <= b && b <= 'z' }
func isDigit(b byte) bool  { return '0' <= b && b <= '9' }
