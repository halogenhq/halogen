package admin

//#region forms/translatable-fields/driver
import (
	"context"

	"shop/models"
)

// translations reads and writes the product's summary as the JSON map that its
// column holds, falling back to English.
type translations struct{}

func (translations) IsTranslatable(model any, column string) bool {
	_, isProduct := model.(*models.Product)

	return isProduct && column == "summary"
}

func (t translations) GetTranslation(_ context.Context, values map[string]any, locale string, fallback bool) (any, string, bool, error) {
	locales := []string{locale}
	if fallback {
		locales = append(locales, t.FallbackLocale())
	}
	for _, locale := range locales {
		if value, ok := values[locale]; ok && value != nil {
			return value, locale, true, nil
		}
	}

	return nil, "", false, nil
}

func (translations) SetTranslation(_ context.Context, values map[string]any, locale string, value any) error {
	values[locale] = value

	return nil
}

func (translations) ForgetTranslation(_ context.Context, values map[string]any, locale string) error {
	delete(values, locale)

	return nil
}

func (translations) FallbackLocale() string {
	return "en"
}

//#endregion forms/translatable-fields/driver
