package localize

import (
	"context"
	"strings"
	"unicode"
	"unicode/utf8"
)

type translationsKey struct{}

// Translations are the messages that a panel's host gives the catalogs that
// the panel shows, such as a plugin's, by catalog name and by locale.
type Translations map[string]map[string]map[string]string

// WithTranslations returns ctx with a panel's translations, which a catalog
// reads before its own messages. A request's context and a job's carry them
// in the process, and a job's payload names the panel alone.
func WithTranslations(ctx context.Context, translations Translations) context.Context {
	if len(translations) == 0 {
		return ctx
	}

	return context.WithValue(ctx, translationsKey{}, translations)
}

// Translated returns the messages that the panel of ctx gives catalog in
// locale, or nil for none.
func Translated(ctx context.Context, catalog, locale string) map[string]string {
	translations, _ := ctx.Value(translationsKey{}).(Translations)
	for tag, messages := range translations[catalog] {
		if strings.EqualFold(tag, locale) {
			return messages
		}
	}

	return nil
}

// Attributes names the attribute map among Translations: what the panel's
// catalog calls each column, by locale and by the column's name, which
// Laravel keeps under validation.attributes.
const Attributes = "validation.attributes"

// Attribute returns what the panel of ctx calls column in locale, or else in
// en, as its attribute map writes it, and whether it calls it anything.
func Attribute(ctx context.Context, locale, column string) (string, bool) {
	for _, tag := range []string{locale, "en"} {
		if attribute, ok := Translated(ctx, Attributes, tag)[column]; ok && attribute != "" {
			return attribute, true
		}
	}

	return "", false
}

// ColumnWords returns column's name in words, in sentence case, as
// first_name reads "First name".
func ColumnWords(column string) string {
	words := strings.Join(strings.FieldsFunc(column, func(c rune) bool { return c == '_' }), " ")

	return UpperFirst(words)
}

// UpperFirst returns text with its first letter in upper case.
func UpperFirst(text string) string {
	first, size := utf8.DecodeRuneInString(text)
	if size == 0 {
		return text
	}

	return string(unicode.ToUpper(first)) + text[size:]
}
