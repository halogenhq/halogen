package admin

//#region forms/translatable-fields/driver
import (
	"context"
	"fmt"
	"maps"

	"go.laravel.com/db"

	"shop/models"
)

// translations reads and writes the product's summary as the JSON map that its
// column holds, falling back to English.
type translations struct{}

func (translations) IsTranslatable(model any, column string) bool {
	_, isProduct := model.(*models.Product)

	return isProduct && column == "summary"
}

func (t translations) GetTranslation(ctx context.Context, record any, column, locale string, fallback bool) (any, string, bool, error) {
	summary, err := summaryOf(record, column)
	if err != nil {
		return nil, "", false, err
	}
	locales := []string{locale}
	if fallback {
		locales = append(locales, t.FallbackLocale(ctx))
	}
	for _, locale := range locales {
		if value, ok := summary[locale]; ok && value != nil {
			return value, locale, true, nil
		}
	}

	return nil, "", false, nil
}

func (translations) SetTranslation(_ context.Context, record any, column, locale string, value any) error {
	summary, err := summaryOf(record, column)
	if err != nil {
		return err
	}
	summary[locale] = value
	record.(*models.Product).Summary = &db.JSON[any]{V: summary}

	return nil
}

func (translations) ForgetTranslation(_ context.Context, record any, column, locale string) error {
	summary, err := summaryOf(record, column)
	if err != nil {
		return err
	}
	delete(summary, locale)
	record.(*models.Product).Summary = &db.JSON[any]{V: summary}

	return nil
}

func (translations) FallbackLocale(context.Context) string {
	return "en"
}

// A copy of the summary's map: a change in place would reach every copy of the product that shares it.
func summaryOf(record any, column string) (map[string]any, error) {
	product, ok := record.(*models.Product)
	if !ok || column != "summary" {
		return nil, fmt.Errorf("translations: %T's %s isn't translatable", record, column)
	}
	var held map[string]any
	if product.Summary != nil {
		held, _ = product.Summary.V.(map[string]any)
	}
	if held == nil {
		return map[string]any{}, nil
	}

	return maps.Clone(held), nil
}

//#endregion forms/translatable-fields/driver
