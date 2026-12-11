// Package admin holds the order's total of the Go edition's page "Configure
// time zones and formatting" (docs/go/panels/time-zones.md).
package admin

//#region panels/time-zones/7
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// OrderForm is the order's form, whose total reads an amount of dollars as
// the formatting locale writes it.
func OrderForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Total).Money("USD").Required())
}

//#endregion panels/time-zones/7
