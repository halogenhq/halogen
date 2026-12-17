package localize

import (
	"context"
	"strings"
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
