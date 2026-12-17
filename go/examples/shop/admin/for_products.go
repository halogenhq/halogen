package admin

import (
	"halogenhq.dev/halogen"

	"shop/admin/plugins"
	"shop/models"
)

// ForProducts gives panel, one of the docs' samples that lists Shop's
// products, what the products resource needs to boot beside it: the content
// locales and the translation driver of Shop's own panel, for the
// translatable summary, and the Stock alerts plugin's module, which draws the
// reorder point.
func ForProducts(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.ContentLocale("en", "English").ContentLocale("vi", "Vietnamese").TranslationDriver(translations{}).
		AssetModules(plugins.ReorderPointModule())
}
