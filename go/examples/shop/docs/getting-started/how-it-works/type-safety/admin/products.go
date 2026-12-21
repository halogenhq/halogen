// Package admin holds the samples of the page "Types, boot checks and request
// checks" (docs/getting-started/how-it-works.md) that a panel's package holds.
package admin

//#region getting-started/how-it-works/type-safety-1
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ProductForm is the products' form: the SKU as text of 32 characters at
// most, the stock as a number of units from 0, and the featured flag as a
// switch.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).Required().MaxLength(32),
		form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
		form.NewToggle(&p.Featured),
	)
}

//#endregion getting-started/how-it-works/type-safety-1
