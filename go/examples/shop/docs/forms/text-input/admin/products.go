package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/text-input/11

// StockForm keeps the stock from falling below zero.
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

// StockSteps changes the stock by six units at a time.
func StockSteps(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).Step(6))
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
	return form.New(form.NewTextInput(&p.Stock).Suffix("units"))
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

type Quote struct {
	Amount int64 `json:"amount"`
}

func QuoteFields(q *Quote) []form.Component {
	return []form.Component{
		form.NewTextInput(&q.Amount).
			Required().
			Suffix("VND").
			Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 0}}),
	}
}

//#endregion forms/text-input/25

//#region forms/text-input/minor-units

type Refund struct {
	Amount int64 `json:"amount"`
}

func RefundFields(r *Refund) []form.Component {
	return []form.Component{
		form.NewTextInput(&r.Amount).Money("USD").MinorUnits().MinValue(50),
	}
}

//#endregion forms/text-input/minor-units

//#region forms/text-input/money-from

type Repayment struct {
	Amount   int64  `json:"amount"`
	Currency string `json:"currency"`
}

func RepaymentFields(r *Repayment) []form.Component {
	return []form.Component{
		form.NewCurrencySelect(&r.Currency).Only("EUR", "JPY", "USD").Required(),
		form.NewTextInput(&r.Amount).Money("USD").MoneyFrom(&r.Currency).MinorUnits(),
	}
}

//#endregion forms/text-input/money-from

//#region forms/text-input/32

// SlugForm fills the product's slug from its name until the user edits it.
func SlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name),
		form.NewTextInput(&p.Slug).DeriveFrom(&p.Name, schema.DeriveTransformSlug).Required().Unique(),
	)
}

//#endregion forms/text-input/32

func SKUFormat(p *models.Product) *form.Form {
	return form.New(
		//#region forms/text-input/pattern
		form.NewTextInput(&p.SKU).Label("SKU").Mask(schema.Mask{Pattern: new("aaa-9999")}),
		//#endregion forms/text-input/pattern
	)
}
