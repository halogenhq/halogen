package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/text-input/11

// StockForm counts the units in stock, none at least.
func StockForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"))
}

//#endregion forms/text-input/11

//#region forms/text-input/12

// PriceForm takes a price of up to $10,000.
func PriceForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Price).Prefix("$").MinValue(0).MaxValue(10_000))
}

//#endregion forms/text-input/12

//#region forms/text-input/13

// CentsForm steps the price by a cent.
func CentsForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Price).Step(0.01))
}

//#endregion forms/text-input/13

//#region forms/text-input/14

// BoxesForm stocks the product by the box of six.
func BoxesForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).MinValue(0).MultipleOf(6))
}

//#endregion forms/text-input/14

//#region forms/text-input/18

// UnitsForm shows the unit after the stock.
func UnitsForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).Required().Suffix("units"))
}

//#endregion forms/text-input/18

//#region forms/text-input/24

// DollarsForm shows the price in US dollars, as the request's locale writes
// them.
func DollarsForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Price).Required().Money("USD").MinValue(0))
}

//#endregion forms/text-input/24

//#region forms/text-input/25

// MaskedPriceForm groups the price's thousands as the user types it.
func MaskedPriceForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Price).
			Prefix("$").
			MinValue(0).
			Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 2}}),
	)
}

//#endregion forms/text-input/25

//#region forms/text-input/32

// SlugForm fills the product's slug from its name until the user edits it.
func SlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Slug).DeriveFrom(&p.Name, schema.DeriveTransformSlug).Required().Unique(),
	)
}

//#endregion forms/text-input/32
