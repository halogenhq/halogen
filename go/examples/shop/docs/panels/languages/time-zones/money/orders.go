// Package admin holds the order's total for docs/panels/languages.md.
package admin

//#region panels/languages/time-zones-7
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// OrderForm is the order's form, whose total reads an amount of dollars as
// the formatting locale writes it.
func OrderForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Total).Money("USD").Required())
}

//#endregion panels/languages/time-zones-7
