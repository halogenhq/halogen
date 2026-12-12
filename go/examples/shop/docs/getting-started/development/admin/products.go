// Package admin holds the sample of the Go edition's page "Run and develop a
// panel" (docs/go/getting-started/development.md) that a panel's package
// holds.
package admin

//#region getting-started/development/2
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

//#endregion getting-started/development/2
