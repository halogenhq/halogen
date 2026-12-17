package bind_test

import (
	"context"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Falls back to English.
type englishFallback struct{}

func (englishFallback) GetTranslation(_ context.Context, translations map[string]any, locale string, fallback bool) (any, string, bool, error) {
	locales := []string{locale}
	if fallback {
		locales = append(locales, "en")
	}
	for _, locale := range locales {
		if value, ok := translations[locale]; ok && value != nil {
			return value, locale, true, nil
		}
	}

	return nil, "", false, nil
}

func (englishFallback) FallbackLocale() string { return "en" }

func inVietnamese(t *testing.T) context.Context {
	t.Helper()
	ctx := bind.WithContentLocales(t.Context(), schema.FormLocales{
		Available: []schema.ContentLocale{{Code: "en", Label: "English"}, {Code: "vi", Label: "Vietnamese"}},
		Active:    "en",
	})

	return bind.WithTranslations(bind.WithShownContentLocale(ctx, "vi"), englishFallback{})
}

func TestAShownValueComesFromItsLocaleOrTheFallbackWhichMarksIt(t *testing.T) {
	row := schema.ResourceRecord{
		"slug":    []byte(`"towel"`),
		"summary": []byte(`{"en":"Linen","vi":"Vải lanh"}`),
		"tagline": []byte(`{"en":"Woven tight"}`),
		"note":    []byte(`null`),
	}
	if err := bind.TranslateRecord(inVietnamese(t), row, []string{"summary", "tagline", "note"}); err != nil {
		t.Fatal(err)
	}
	want := map[string]string{
		"slug": `"towel"`, "summary": `"Vải lanh"`, "tagline": `"Woven tight"`, "note": `null`,
		schema.RecordLocales: `{"tagline":"en"}`,
	}
	got := map[string]string{}
	for name, value := range row {
		got[name] = string(value)
	}
	if !reflect.DeepEqual(got, want) {
		t.Errorf("the row reads %v", got)
	}
}

func TestASearchLooksInTheShownLocaleAndTheFallback(t *testing.T) {
	ctx := inVietnamese(t)
	if got := bind.SearchedLocales(ctx); !reflect.DeepEqual(got, []string{"vi", "en"}) {
		t.Errorf("a search in Vietnamese looks in %v", got)
	}
	if got := bind.SearchedLocales(bind.WithShownContentLocale(ctx, "en")); !reflect.DeepEqual(got, []string{"en"}) {
		t.Errorf("a search in English looks in %v", got)
	}
}
