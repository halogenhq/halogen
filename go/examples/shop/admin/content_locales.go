package admin

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// ContentLocales gives panel, one of the docs' samples that lists the
// products, the content locales and the translation driver of Shop's own
// panel, which the product's translatable summary needs to boot.
func ContentLocales(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.ContentLocale("en", "English").ContentLocale("vi", "Vietnamese").TranslationDriver(translations{})
}
