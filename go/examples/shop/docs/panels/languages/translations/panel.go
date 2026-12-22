// Package admin holds the panel that rewords a plugin's catalog for
// docs/panels/languages.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

type stockAlertsText string

// StockAlerts is the plugin's catalog, in English alone.
var StockAlerts = i18n.NewCatalog[stockAlertsText]("stock-alerts", "reorder").
	Messages("en", []byte(`{"reorder": "Reorder at"}`))

// Panel words the plugin in Vietnamese.
func Panel() *halogen.Panel[models.User] {
	//#region panels/languages/catalog-translations
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Catalog(StockAlerts).
		CatalogTranslations(StockAlerts, "vi", []byte(`{"reorder": "Nhập thêm khi còn"}`))
	//#endregion panels/languages/catalog-translations
}
