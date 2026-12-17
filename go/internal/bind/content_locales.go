package bind

import (
	"context"
	"encoding/json/v2"
	"slices"

	"halogenhq.dev/halogen/schema"
)

type (
	contentLocalesKey struct{}
	shownLocaleKey    struct{}
	translationsKey   struct{}
)

// Translations reads a translatable column's JSON map, as the panel's
// translation driver does.
type Translations interface {
	// GetTranslation returns what translations holds in locale, or with
	// fallback in the locale that the driver falls back to, with the locale
	// that holds it, and false when neither holds a value.
	GetTranslation(ctx context.Context, translations map[string]any, locale string, fallback bool) (value any, from string, ok bool, err error)
	// FallbackLocale returns the locale that a read with the fallback falls
	// back to, or "" when reads don't fall back.
	FallbackLocale() string
}

// WithShownContentLocale returns ctx with locale, one of the content
// locales, as the one that the request's tables and infolists show.
func WithShownContentLocale(ctx context.Context, locale string) context.Context {
	return context.WithValue(ctx, shownLocaleKey{}, locale)
}

// ShownContentLocale returns the content locale that the request's tables
// and infolists show, or "" outside a panel that names any.
func ShownContentLocale(ctx context.Context) string {
	locale, _ := ctx.Value(shownLocaleKey{}).(string)

	return locale
}

// WithTranslations returns ctx with the panel's translation driver.
func WithTranslations(ctx context.Context, translations Translations) context.Context {
	return context.WithValue(ctx, translationsKey{}, translations)
}

// TranslationsOf returns the panel's translation driver that ctx carries,
// and false without one.
func TranslationsOf(ctx context.Context) (Translations, bool) {
	translations, ok := ctx.Value(translationsKey{}).(Translations)

	return translations, ok
}

// SearchedLocales returns the content locales whose values a search of a
// translatable column looks in: the shown one, then the driver's fallback
// when the panel names it.
func SearchedLocales(ctx context.Context) []string {
	shown := ShownContentLocale(ctx)
	if shown == "" {
		return nil
	}
	locales := []string{shown}
	if translations, ok := TranslationsOf(ctx); ok {
		if fallback := translations.FallbackLocale(); fallback != shown && slices.Contains(ContentLocaleCodes(ctx), fallback) {
			locales = append(locales, fallback)
		}
	}

	return locales
}

// Translate puts in values, a row's or an infolist's, the value of each of
// names in the request's shown content locale, as the panel's driver reads
// it with its fallback, and under schema.RecordLocales the locale that gave
// each value that came from the fallback.
func Translate(ctx context.Context, values map[string]any, names []string) error {
	translations, ok := TranslationsOf(ctx)
	locale := ShownContentLocale(ctx)
	if len(names) == 0 || !ok || locale == "" {
		return nil
	}
	fallbacks := map[string]any{}
	for _, name := range names {
		value, present := values[name]
		if !present {
			continue
		}
		held, _ := value.(map[string]any)
		shown, from, found, err := translations.GetTranslation(ctx, held, locale, true)
		if err != nil {
			return err
		}
		switch {
		case !found:
			values[name] = nil
		case from != locale:
			values[name] = shown
			fallbacks[name] = from
		default:
			values[name] = shown
		}
	}
	if len(fallbacks) > 0 {
		values[schema.RecordLocales] = fallbacks
	}

	return nil
}

// TranslateRecord puts in record, a list's row or a page's record, the value
// of each of names in the request's shown content locale, as [Translate]
// does.
func TranslateRecord(ctx context.Context, record schema.ResourceRecord, names []string) error {
	if _, ok := TranslationsOf(ctx); !ok || len(names) == 0 {
		return nil
	}
	values := map[string]any{}
	for _, name := range names {
		raw, ok := record[name]
		if !ok {
			continue
		}
		var value any
		if err := json.Unmarshal(raw, &value); err != nil {
			return err
		}
		values[name] = value
	}
	if err := Translate(ctx, values, names); err != nil {
		return err
	}
	for name, value := range values {
		encoded, err := json.Marshal(value)
		if err != nil {
			return err
		}
		record[name] = encoded
	}

	return nil
}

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
