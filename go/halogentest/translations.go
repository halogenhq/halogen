package halogentest

import (
	"context"
	"reflect"
	"slices"

	"halogenhq.dev/halogen"
)

// FakeTranslations is a [halogen.TranslationDriver] over the JSON maps
// themselves, for the tests of a panel with translatable fields where no
// translations plugin is installed: a value is the one that its map holds
// in the locale, or with the fallback in the Fallback locale:
//
//	panel.ContentLocale("en", "English").ContentLocale("vi", "Vietnamese").
//		TranslationDriver(halogentest.NewFakeTranslations().Translates[models.Meetup]("title"))
type FakeTranslations struct {
	columns  map[reflect.Type][]string
	fallback string
}

var _ halogen.TranslationDriver = (*FakeTranslations)(nil)

// NewFakeTranslations returns a driver that translates no column yet.
func NewFakeTranslations() *FakeTranslations {
	return &FakeTranslations{columns: map[reflect.Type][]string{}}
}

// Translates translates columns of the model M.
func (f *FakeTranslations) Translates[M any](columns ...string) *FakeTranslations {
	model := reflect.TypeFor[M]()
	f.columns[model] = append(f.columns[model], columns...)

	return f
}

// Fallback falls back to locale's value when a map holds none in the
// locale asked for.
func (f *FakeTranslations) Fallback(locale string) *FakeTranslations {
	f.fallback = locale

	return f
}

// IsTranslatable reports whether Translates named column of model's type.
func (f *FakeTranslations) IsTranslatable(model any, column string) bool {
	t := reflect.TypeOf(model)
	if t != nil && t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return slices.Contains(f.columns[t], column)
}

// GetTranslation returns translations' value in locale, or with fallback in
// the Fallback locale, with the locale that holds it.
func (f *FakeTranslations) GetTranslation(_ context.Context, translations map[string]any, locale string, fallback bool) (any, string, bool, error) {
	locales := []string{locale}
	if fallback && f.fallback != "" {
		locales = append(locales, f.fallback)
	}
	for _, locale := range locales {
		if value, ok := translations[locale]; ok && value != nil {
			return value, locale, true, nil
		}
	}

	return nil, "", false, nil
}

// SetTranslation sets locale's value in translations.
func (f *FakeTranslations) SetTranslation(_ context.Context, translations map[string]any, locale string, value any) error {
	translations[locale] = value

	return nil
}

// ForgetTranslation removes locale from translations.
func (f *FakeTranslations) ForgetTranslation(_ context.Context, translations map[string]any, locale string) error {
	delete(translations, locale)

	return nil
}

// FallbackLocale returns the Fallback locale, or "" without one.
func (f *FakeTranslations) FallbackLocale() string {
	return f.fallback
}
