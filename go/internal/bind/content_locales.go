package bind

import (
	"context"
	"slices"

	"halogenhq.dev/halogen/schema"
)

type contentLocalesKey struct{}

// WithContentLocales returns ctx with the panel's content locales as the
// request reads them: each labelled in its locale, and the one that a form
// shows first.
func WithContentLocales(ctx context.Context, locales schema.FormLocales) context.Context {
	if len(locales.Available) == 0 {
		return ctx
	}

	return context.WithValue(ctx, contentLocalesKey{}, locales)
}

// ContentLocalesOf returns the content locales that ctx carries, and false
// outside a panel that names any.
func ContentLocalesOf(ctx context.Context) (schema.FormLocales, bool) {
	locales, ok := ctx.Value(contentLocalesKey{}).(schema.FormLocales)

	return locales, ok
}

// ContentLocaleCodes returns the codes of the content locales that ctx
// carries, in the panel's order.
func ContentLocaleCodes(ctx context.Context) []string {
	locales, _ := ContentLocalesOf(ctx)
	codes := make([]string, len(locales.Available))
	for i, locale := range locales.Available {
		codes[i] = locale.Code
	}

	return codes
}

// FirstContentLocale returns the panel's first content locale on ctx, whose
// value an expression over a translatable field reads, or "" without one.
func FirstContentLocale(ctx context.Context) string {
	if codes := ContentLocaleCodes(ctx); len(codes) > 0 {
		return codes[0]
	}

	return ""
}

// LocalesRequired returns the content locales in which the input needs a
// value when the operation requires it: those that it names, or else first,
// the panel's first.
func (i Input) LocalesRequired(first string) []string {
	if len(i.RequiredLocales) > 0 {
		return i.RequiredLocales
	}
	if first == "" {
		return nil
	}

	return []string{first}
}

// Translatable returns the columns of the translatable inputs among inputs.
func Translatable(inputs []Input) []string {
	var columns []string
	for _, input := range inputs {
		if input.Translatable && !slices.Contains(columns, input.Field.Column) {
			columns = append(columns, input.Field.Column)
		}
	}

	return columns
}

// InLocale returns values as the inputs' expressions read them: the value of
// each translatable input in first, the panel's first content locale.
func InLocale(inputs []Input, values map[string]any, first string) map[string]any {
	translatable := Translatable(inputs)
	if len(translatable) == 0 {
		return values
	}

	return schema.InLocale(values, translatable, first)
}
