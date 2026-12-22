package admin

//#region panels/languages/label-with
import (
	"halogenhq.dev/halogen/i18n"

	"shop/models"
)

func labels(product *models.Product, units int) []i18n.Label {
	return []i18n.Label{
		i18n.LabelWith("SKU :code", "code", product.SKU),
		i18n.LabelCount(units, ":count unit left", ":count units left"),
	}
}

//#endregion panels/languages/label-with
