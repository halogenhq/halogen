// Package admin holds the samples of docs/forms/slider.md.
package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/slider/1

// DiscountForm slides the customer's discount.
func DiscountForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSlider(&c.Discount).
			HelperText("Percent off every order the customer places."),
	)
}

//#endregion forms/slider/1

//#region forms/slider/3

// DiscountRangeForm bounds the discount.
func DiscountRangeForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSlider(&c.Discount).MinValue(0).MaxValue(30),
	)
}

//#endregion forms/slider/3

//#region forms/slider/step

// DiscountStepForm moves five percent at a time.
func DiscountStepForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSlider(&c.Discount).MaxValue(30).Step(5),
	)
}

//#endregion forms/slider/step

//#region forms/slider/4

// StockLevelsForm slides both ends of the stock to keep.
func StockLevelsForm(p *models.Product) *form.Form {
	return form.New(
		// The warehouse reorders below the low end, up to the high end.
		form.NewSlider(&p.StockLevels).MaxValue(200).Step(10),
	)
}

//#endregion forms/slider/4
