// Package admin holds the samples of the page "Validation rules"
// (docs/forms/validation.md) that a panel's package holds.
package admin

//#region forms/validation/validation-rules-1
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// SKUForm calls the SKU a stock code in its errors, and words the error of
// a code too long for the labels.
func SKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).
			Required().
			MaxLength(32).
			ValidationAttribute("stock code").
			ValidationMessage(form.RuleKindMaxLength, "The :attribute must fit within :max characters."),
	)
}

//#endregion forms/validation/validation-rules-1
