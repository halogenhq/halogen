// Package langtest gives a test an application whose lang files hold its
// Vietnamese words.
package langtest

import (
	"context"
	"encoding/json/v2"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
)

// Words are the Vietnamese translations of English texts.
type Words map[string]string

// In returns the context of an application with the words, in locale.
func (w Words) In(t testing.TB, locale string) context.Context {
	t.Helper()

	return lang.WithLocale(laraveltest.New(t, laravel.Options{Translations: w.Files(t)}).Context(), locale)
}

// Files returns the words as the application's lang files.
func (w Words) Files(t testing.TB) fstest.MapFS {
	t.Helper()
	data, err := json.Marshal(w)
	if err != nil {
		t.Fatal(err)
	}

	return fstest.MapFS{"vi.json": {Data: data}}
}
