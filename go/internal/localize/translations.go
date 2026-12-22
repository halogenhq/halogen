package localize

import (
	"cmp"
	"context"
	"strings"
	"sync"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/lang"
)

// Locale returns the language of ctx as a BCP 47 tag, and false outside an
// application, as while a panel boots.
func Locale(ctx context.Context) (tag string, ok bool) {
	// lang.Locale panics when ctx has no application, and says it no other way.
	defer func() {
		if recover() != nil {
			tag, ok = "", false
		}
	}()

	return strings.ReplaceAll(lang.Locale(ctx), "_", "-"), true
}

// Translate returns text in the language of ctx, from the application's lang
// files, with its placeholders in place, or text without a translation.
func Translate(ctx context.Context, text string) string {
	if _, ok := Locale(ctx); !ok || text == "" {
		return text
	}

	return lang.Get(ctx, text)
}

// TranslateCount returns the form of plural for count in the language of ctx,
// as Translate does, with its placeholders in place, :count among them.
func TranslateCount(ctx context.Context, count int, singular, plural string) string {
	english := plural
	if count == 1 {
		english = singular
	}
	if _, ok := Locale(ctx); !ok {
		return english
	}

	return lang.Choice(ctx, count, singular, plural, "count", ":count")
}

// TranslateFraction returns the other form of plural in the language of ctx,
// for a language whose whole numbers all take another.
func TranslateFraction(ctx context.Context, singular, plural string) string {
	return lang.Choice(ctx, 1.5, singular, plural, "count", ":count")
}

type missesKey struct{}

// Misses are the texts that a language has no translation of.
type Misses struct {
	mu    sync.Mutex
	texts map[string]bool
}

// WithMisses returns ctx, which notes the texts that its language has no
// translation of in the misses that it returns.
func WithMisses(ctx context.Context) (context.Context, *Misses) {
	misses := &Misses{texts: map[string]bool{}}

	return context.WithValue(ctx, missesKey{}, misses), misses
}

// Texts returns the texts that were missed.
func (m *Misses) Texts() []string {
	m.mu.Lock()
	defer m.mu.Unlock()
	texts := make([]string, 0, len(m.texts))
	for text := range m.texts {
		texts = append(texts, text)
	}

	return texts
}

// Missed notes that the language of ctx has no translation of text.
func Missed(ctx context.Context, text string) {
	misses, ok := ctx.Value(missesKey{}).(*Misses)
	if !ok || !strings.ContainsFunc(text, unicode.IsLetter) {
		return
	}
	misses.mu.Lock()
	defer misses.mu.Unlock()
	misses.texts[text] = true
}

type attributesKey struct{}

// AttributesPrefix begins the key of what a panel's translations call a
// column, which ends with the column's name, as Laravel names it.
const AttributesPrefix = "validation.attributes."

// Attributes are what a panel calls each column, by locale and by the
// column's name.
type Attributes map[string]map[string]string

// WithAttributes returns ctx with what its panel calls each column.
func WithAttributes(ctx context.Context, attributes Attributes) context.Context {
	if len(attributes) == 0 {
		return ctx
	}

	return context.WithValue(ctx, attributesKey{}, attributes)
}

// Attribute returns what the panel of ctx calls column in locale, or in its
// language, or else the lang files' translation of what it calls it in en or
// of the column's name in words, with its first letter in upper case.
func Attribute(ctx context.Context, locale, column string) string {
	attributes, _ := ctx.Value(attributesKey{}).(Attributes)
	called := func(tag string) string {
		for known, columns := range attributes {
			if strings.EqualFold(known, tag) {
				return UpperFirst(columns[column])
			}
		}
		return ""
	}
	language, _, _ := strings.Cut(locale, "-")
	for _, tag := range []string{locale, language} {
		if attribute := called(tag); attribute != "" {
			return attribute
		}
	}
	words := cmp.Or(called("en"), ColumnWords(column))
	if _, ok := Locale(ctx); !ok {
		return words
	}
	// Laravel's validation names a field by its lowercase words.
	for _, text := range []string{words, strings.ToLower(words)} {
		if translated := lang.Get(ctx, text); translated != text {
			return UpperFirst(translated)
		}
	}
	Missed(ctx, words)

	return words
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
