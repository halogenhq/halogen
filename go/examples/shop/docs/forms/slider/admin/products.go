package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/slider/4

// StockLevelsForm slides the stock the warehouse keeps for a product: it
// reorders below the low end, up to the high end.
func StockLevelsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSlider(&p.StockLevels).MaxValue(200).Step(10),
	)
}

//#endregion forms/slider/4
