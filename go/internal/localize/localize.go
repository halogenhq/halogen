// Package localize holds what package i18n and the panel share beneath the
// messages: the placeholders of a message, the checks of a language tag and a
// currency, and the cookie of the locale that a user chose.
package localize

import (
	"fmt"
	"strings"

	"golang.org/x/text/language"
)

// Cookie is the cookie that keeps the locale that a user chose in a
// panel's user menu, under the panel's path.
const Cookie = "halogen_locale"

// Replace replaces each :name in message with replace's value of name, in
// one pass, so that a value can't bring in another placeholder. An unknown
// :name stays as it is.
func Replace(message string, replace map[string]string) string {
	if len(replace) == 0 {
		return message
	}
	var text strings.Builder
	rest := message
	for {
		colon := strings.IndexByte(rest, ':')
		if colon < 0 {
			break
		}
		text.WriteString(rest[:colon])
		after := rest[colon+1:]
		length := strings.IndexFunc(after, func(c rune) bool { return !IsAlphanumeric(c) && c != '_' })
		if length < 0 {
			length = len(after)
		}
		if value, ok := replace[after[:length]]; ok && length > 0 {
			text.WriteString(value)
			rest = after[length:]
			continue
		}
		text.WriteByte(':')
		rest = after
	}
	text.WriteString(rest)

	return text.String()
}

// IsAlphanumeric reports whether c is an ASCII letter or digit.
func IsAlphanumeric(c rune) bool {
	return 'a' <= c && c <= 'z' || 'A' <= c && c <= 'Z' || '0' <= c && c <= '9'
}

// Tag returns locale as the Unicode BCP 47 locale identifier that Intl
// reads, from Laravel's spelling of it too, such as pt_BR: a language, then a
// script, a region, variants and extensions in their places. It fails for any
// other, such as en-US-US or en-a.
func Tag(locale string) (string, error) {
	tag := strings.ReplaceAll(locale, "_", "-")
	parsed, err := language.Raw.Parse(tag)
	if err != nil || !strings.EqualFold(parsed.String(), tag) || strings.HasPrefix(strings.ToLower(tag), "x-") {
		return "", fmt.Errorf("%q isn't a BCP 47 language tag, such as \"vi\" or \"vi-VN\"", locale)
	}

	return tag, nil
}

// CheckCurrency returns code, an ISO 4217 currency code such as VND, in
// upper case, as Intl.NumberFormat names it, and fails when it isn't three
// ASCII letters.
func CheckCurrency(code string) (string, error) {
	if len(code) != 3 || strings.ContainsFunc(code, func(c rune) bool { return (c < 'a' || c > 'z') && (c < 'A' || c > 'Z') }) {
		return "", fmt.Errorf("%q isn't an ISO 4217 currency code of three letters, such as \"VND\" or \"USD\"", code)
	}

	return strings.ToUpper(code), nil
}
