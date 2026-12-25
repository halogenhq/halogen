package halogentest

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"

	"halogenhq.dev/halogen/internal/bind"
)

// FakeTranslations is a [halogen.TranslationDriver] over the records' JSON
// maps themselves, for the tests of a panel with translatable fields where no
// translations plugin is installed: a value is the one that the record's map
// holds in the locale, or with the fallback in the Fallback locale. It runs no
// mutator, accessor or event:
//
//	panel.ContentLocale("en", "English").ContentLocale("vi", "Vietnamese").
//		TranslationDriver(halogentest.NewFakeTranslations().Translates(func(m *models.Meetup) []any { return []any{&m.Title} }))
type FakeTranslations struct {
	columns  map[reflect.Type][]string
	fallback string
}

var _ halogen.TranslationDriver = (*FakeTranslations)(nil)

// NewFakeTranslations returns a driver that translates no column yet.
func NewFakeTranslations() *FakeTranslations {
	return &FakeTranslations{columns: map[reflect.Type][]string{}}
}

// Translates translates the columns of the model M that columns returns
// pointers to. It panics on a pointer that names none.
func (f *FakeTranslations) Translates[M any](columns func(record *M) []any) *FakeTranslations {
	names, err := bind.ColumnsBy(columns)
	if err != nil {
		panic(fmt.Sprintf("halogentest: %v", err))
	}
	model := reflect.TypeFor[M]()
	f.columns[model] = append(f.columns[model], names...)

	return f
}

// Fallback falls back to locale's value when a record holds none in the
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

// GetTranslation returns record's value of column in locale, or with
// fallback in the Fallback locale, with the locale that holds it.
func (f *FakeTranslations) GetTranslation(_ context.Context, record any, column, locale string, fallback bool) (any, string, bool, error) {
	translations, err := translationsOf(record, column)
	if err != nil {
		return nil, "", false, err
	}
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

// SetTranslation sets record's value of column in locale.
func (f *FakeTranslations) SetTranslation(_ context.Context, record any, column, locale string, value any) error {
	translations, err := translationsOf(record, column)
	if err != nil {
		return err
	}
	translations[locale] = value

	return setTranslations(record, column, translations)
}

// ForgetTranslation removes record's value of column in locale.
func (f *FakeTranslations) ForgetTranslation(_ context.Context, record any, column, locale string) error {
	translations, err := translationsOf(record, column)
	if err != nil {
		return err
	}
	delete(translations, locale)

	return setTranslations(record, column, translations)
}

// FallbackLocale returns the Fallback locale, or "" without one.
func (f *FakeTranslations) FallbackLocale(context.Context) string {
	return f.fallback
}

func columnOf(record any, column string) (reflect.Value, error) {
	value := reflect.ValueOf(record)
	if value.Kind() != reflect.Pointer || value.Elem().Kind() != reflect.Struct {
		return reflect.Value{}, fmt.Errorf("halogentest: a record is a pointer to a model, not a %T", record)
	}
	for _, field := range db.Fields(value.Elem().Type()) {
		if field.Column == column {
			return value.Elem().FieldByIndex(field.Index), nil
		}
	}

	return reflect.Value{}, fmt.Errorf("halogentest: %T has no column %s", record, column)
}

func translationsOf(record any, column string) (map[string]any, error) {
	field, err := columnOf(record, column)
	if err != nil {
		return nil, err
	}
	encoded, err := json.Marshal(field.Interface())
	if err != nil {
		return nil, err
	}
	translations := map[string]any{}
	if err := json.Unmarshal(encoded, &translations); err != nil {
		return nil, fmt.Errorf("halogentest: %T's %s holds no map of locales: %w", record, column, err)
	}
	if translations == nil {
		translations = map[string]any{}
	}

	return translations, nil
}

func setTranslations(record any, column string, translations map[string]any) error {
	field, err := columnOf(record, column)
	if err != nil {
		return err
	}
	encoded, err := json.Marshal(translations)
	if err != nil {
		return err
	}
	decoded := reflect.New(field.Type())
	if err := json.Unmarshal(encoded, decoded.Interface()); err != nil {
		return err
	}
	field.Set(decoded.Elem())

	return nil
}
