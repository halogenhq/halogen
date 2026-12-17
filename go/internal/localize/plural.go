package localize

import (
	"slices"
	"strings"

	"golang.org/x/text/feature/plural"
	"golang.org/x/text/language"
)

// pluralCategories are the CLDR plural categories, which the keys of a
// counted message's forms end in.
var pluralCategories = []string{"zero", "one", "two", "few", "many", "other"}

var categoryOf = map[plural.Form]string{
	plural.Zero: "zero",
	plural.One:  "one",
	plural.Two:  "two",
	plural.Few:  "few",
	plural.Many: "many",
}

// PluralCategory returns the CLDR plural category of count in locale, as
// Intl.PluralRules names it, so that the server and the renderer pick the
// same form: other where the rules don't read the locale.
func PluralCategory(locale string, count int) string {
	tag, err := language.Parse(locale)
	if err != nil {
		return "other"
	}
	if category, ok := categoryOf[plural.Cardinal.MatchPlural(tag, max(count, -count), 0, 0, 0, 0)]; ok {
		return category
	}

	return "other"
}

// Counted returns the form of the counted message key for count among
// messages, a locale's, as the renderer picks it: the key's own message, or
// else its category's form, or else its other form.
func Counted(messages map[string]string, locale, key string, count int) (string, bool) {
	for _, candidate := range []string{key, key + "." + PluralCategory(locale, count), key + ".other"} {
		if message, ok := messages[candidate]; ok {
			return message, true
		}
	}

	return "", false
}

// HasMessage reports whether messages hold key's message, or its other form
// as a counted message's.
func HasMessage(messages map[string]string, key string) bool {
	_, ok := messages[key]
	if !ok {
		_, ok = messages[key+".other"]
	}

	return ok
}

// IsPluralForm reports whether key is a plural form of a key that declared
// holds, such as rows.few of rows.
func IsPluralForm(key string, declared func(string) bool) bool {
	i := strings.LastIndexByte(key, '.')

	return i >= 0 && slices.Contains(pluralCategories, key[i+1:]) && declared(key[:i])
}
