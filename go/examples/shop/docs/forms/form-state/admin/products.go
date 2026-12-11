// Package admin holds the sample of the Go edition's page "Form values and
// their lifecycle" (docs/go/forms/form-state.md) that a panel's package
// holds.
package admin

//#region forms/form-state/1
import (
	"strings"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// SKU shows a product's SKU in capitals, whatever case it is stored in.
func SKU(p *models.Product) *form.TextInput {
	return form.NewTextInput(&p.SKU).AfterStateHydrated(strings.ToUpper)
}

//#endregion forms/form-state/1
