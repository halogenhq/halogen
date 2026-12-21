package admin

//#region forms/expressions/transforming-values-6
import (
	"strings"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// SKU shows a product's SKU in capitals, whatever case it is stored in.
func SKU(p *models.Product) *form.TextInput {
	return form.NewTextInput(&p.SKU).AfterStateHydrated(strings.ToUpper)
}

//#endregion forms/expressions/transforming-values-6
