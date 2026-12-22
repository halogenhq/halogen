package messages

import (
	"context"
	"strings"
	"sync"
	"unicode"
	"unicode/utf8"
)

type translatorKey struct{}

// With returns ctx with t, the panel's translator, whose messages Message
// reads.
func With(ctx context.Context, t *Translator) context.Context {
	return context.WithValue(ctx, translatorKey{}, t)
}

// Message returns key's message in the locale of ctx, from the translator
// that With gave ctx, or else from Halogen's own messages.
func Message(ctx context.Context, key string) string {
	if t, ok := ctx.Value(translatorKey{}).(*Translator); ok {
		return t.Message(ctx, key)
	}
	if t, err := english(); err == nil {
		return t.Message(ctx, key)
	}

	return key
}

// Attribute returns message with attribute in place of its :attribute, and
// of :Attribute and :ATTRIBUTE in their cases, as Laravel's validator
// replaces them.
func Attribute(message, attribute string) string {
	first, size := utf8.DecodeRuneInString(attribute)
	capitalized := string(unicode.ToUpper(first)) + attribute[size:]
	if attribute == "" {
		capitalized = ""
	}

	return strings.NewReplacer(":attribute", attribute, ":Attribute", capitalized, ":ATTRIBUTE", strings.ToUpper(attribute)).Replace(message)
}

// Choice returns the form of key's counted message that the plural rules of
// the locale of ctx give count, as Message reads it.
func Choice(ctx context.Context, key string, count int) string {
	if t, ok := ctx.Value(translatorKey{}).(*Translator); ok {
		return t.Choice(ctx, key, count)
	}
	if t, err := english(); err == nil {
		return t.Choice(ctx, key, count)
	}

	return key
}

var english = sync.OnceValues(New)
