package bind

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
)

type (
	contentLocalesKey struct{}
	shownLocaleKey    struct{}
	translationsKey   struct{}
)

// Translations reads a translatable column of a record, as the panel's
// translation driver does.
type Translations interface {
	// IsTranslatable reports whether column of model, a pointer to a zero
	// record, holds translations.
	IsTranslatable(model any, column string) bool
	// GetTranslation returns record's value of column in locale, or with
	// fallback in the locale that the driver falls back to for record, with
	// the locale that holds it, and false when neither holds a value.
	GetTranslation(ctx context.Context, record any, column, locale string, fallback bool) (value any, from string, ok bool, err error)
	// FallbackLocale returns the locale that a read with the fallback falls
	// back to in ctx's application, or "" when reads don't fall back.
	FallbackLocale(ctx context.Context) string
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
		if fallback := translations.FallbackLocale(ctx); fallback != shown && slices.Contains(ContentLocaleCodes(ctx), fallback) {
			locales = append(locales, fallback)
		}
	}

	return locales
}

// TranslatedColumns returns those of columns that the panel's driver on ctx
// translates, of model, a pointer to a zero record.
func TranslatedColumns(ctx context.Context, model any, columns []string) []string {
	translations, ok := TranslationsOf(ctx)
	if !ok {
		return nil
	}

	return slices.DeleteFunc(slices.Clone(columns), func(column string) bool { return !translations.IsTranslatable(model, column) })
}

// TranslateRecord puts in values, a list's row or a page's entry states of
// record, the value of each of names in the request's shown content locale,
// as the panel's driver reads it from record with its fallback, and under
// schema.RecordLocales the locale that gave each value that came from the
// fallback.
func TranslateRecord(ctx context.Context, record any, values schema.ResourceRecord, names []string) error {
	translations, ok := TranslationsOf(ctx)
	locale := ShownContentLocale(ctx)
	if len(names) == 0 || !ok || locale == "" {
		return nil
	}
	fallbacks := map[string]string{}
	for _, name := range names {
		if _, present := values[name]; !present {
			continue
		}
		shown, from, found, err := translations.GetTranslation(ctx, record, name, locale, true)
		if err != nil {
			return err
		}
		if !found {
			shown = nil
		} else if from != locale {
			fallbacks[name] = from
		}
		encoded, err := json.Marshal(shown)
		if err != nil {
			return err
		}
		values[name] = encoded
	}
	if len(fallbacks) == 0 {
		return nil
	}
	encoded, err := json.Marshal(fallbacks)
	values[schema.RecordLocales] = encoded

	return err
}

// translatedTitle returns record's value of column in the request's shown
// content locale, as TranslateRecord does, for a label of record, or "" when
// neither the locale nor the fallback holds one.
func translatedTitle(ctx context.Context, translations Translations, record any, column string) string {
	value, _, found, err := translations.GetTranslation(ctx, record, column, ShownContentLocale(ctx), true)
	if err != nil {
		laravel.Report(ctx, err)
	}
	if !found || value == nil {
		return ""
	}

	return fmt.Sprint(value)
}

func translatesColumn(ctx context.Context, model reflect.Type, column string) bool {
	return len(TranslatedColumns(ctx, reflect.New(model).Interface(), []string{column})) > 0
}

// What c, a translated column, shows of record in the request's shown content locale: its related record's text, nil
// without one, or a list of them when the relationship relates many.
func (c RelatedColumn) translation(ctx context.Context, translations Translations, record any) (any, error) {
	related, err := c.of(record)
	if err != nil || related.IsZero() {
		return nil, err
	}
	text := func(one any) any {
		if title := translatedTitle(ctx, translations, one, c.Column); title != "" {
			return title
		}
		return nil
	}
	if related.Kind() != reflect.Slice {
		return text(related.Interface()), nil
	}
	texts := make([]any, related.Len())
	for i := range texts {
		texts[i] = text(related.Index(i).Addr().Interface())
	}

	return texts, nil
}

// RelatedTranslation returns what an entry shows of column of the records
// that relation relates to record, in the request's shown content locale: a
// text, nil without one, or a list of texts when it relates many. It returns
// false when the panel's driver on ctx doesn't translate the column.
func RelatedTranslation(ctx context.Context, record any, relation Relation, column string) (any, bool, error) {
	translations, ok := TranslationsOf(ctx)
	if !ok || !translatesColumn(ctx, relation.Related, column) {
		return nil, false, nil
	}
	shown, err := RelatedColumn{Relation: relation.Name, Column: column}.translation(ctx, translations, record)
	if texts, ok := shown.([]any); ok {
		shown = slices.DeleteFunc(texts, func(text any) bool { return text == nil })
	}

	return shown, true, err
}

// IsLocaleMap reports whether a field of type t holds a JSON map of content
// locales, as a translatable one does.
func IsLocaleMap(t reflect.Type) bool {
	if t != nil && t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t == reflect.TypeFor[db.JSON[any]]()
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
