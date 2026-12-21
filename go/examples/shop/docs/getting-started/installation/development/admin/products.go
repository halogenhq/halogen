// Package admin holds the sample of the page "Run and develop a panel"
// (docs/getting-started/installation.md) that a panel's package holds.
package admin

//#region getting-started/installation/development-2
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ProductForm requires a product's name, of 255 characters at most.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
	)
}

//#endregion getting-started/installation/development-2
