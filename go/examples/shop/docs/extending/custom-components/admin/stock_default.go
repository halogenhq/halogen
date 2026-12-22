package admin

//#region extending/custom-components/default
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// StockForm starts a product with 20 units in stock.
func StockForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		StockStepper(&p.Stock, StockStepperProps{Step: 10}).Default(20),
	)
}

//#endregion extending/custom-components/default
