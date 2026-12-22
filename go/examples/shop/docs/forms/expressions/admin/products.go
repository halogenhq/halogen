package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/expressions/filled

// SaleForm asks when the sale ends once it has a price.
func SaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateTimePicker(&p.SaleEndsAt).VisibleWhen(form.Field(&p.SalePrice).Filled()),
	)
}

//#endregion forms/expressions/filled

//#region forms/expressions/hidden-when

// PricedSaleForm hides the end of a sale without a price.
func PricedSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateTimePicker(&p.SaleEndsAt).HiddenWhen(form.Field(&p.SalePrice).Blank()),
	)
}

//#endregion forms/expressions/hidden-when

//#region forms/expressions/compare-fields

// SalePriceForm warns about a sale price that isn't lower.
func SalePriceForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Price).Prefix("$"),
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewCallout("The sale price isn't lower than the price").
			Status(schema.StatusWarning).
			VisibleWhen(form.Field(&p.SalePrice).GTEField(form.Field(&p.Price))),
	)
}

//#endregion forms/expressions/compare-fields

//#region forms/expressions/text

// ManualForm takes the manual of an audio product.
func ManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).Label("SKU"),
		form.NewFileUpload(&p.Manual).VisibleWhen(form.Field(&p.SKU).StartsWith("AUD-")),
	)
}

//#endregion forms/expressions/text

//#region forms/expressions/2

// FeaturedForm offers the home page's spot to an active product in stock.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewTextInput(&p.Stock).MinValue(0),
		form.NewToggle(&p.Featured).VisibleWhen(
			form.Field(&p.Status).Eq(models.ProductStatusActive).
				And(form.Field(&p.Stock).GT(0)),
		),
	)
}

//#endregion forms/expressions/2

//#region forms/expressions/5

// StockForm asks about an active product and warns when it runs low.
func StockForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewGroup().
			VisibleWhen(form.Field(&p.Status).Eq(models.ProductStatusActive)).
			Schema(
				form.NewTextInput(&p.Stock).MinValue(0),
				form.NewToggle(&p.Featured),
			),
		form.NewCallout("Running low").
			Description("Reorder before the last units are sold.").
			Status(schema.StatusWarning).
			VisibleWhen(form.Field(&p.Stock).LT(10)),
	)
}

//#endregion forms/expressions/5

//#region forms/expressions/6

// KeptFeaturedForm keeps the featured flag while the status hides it.
func KeptFeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewToggle(&p.Featured).
			VisibleWhen(form.Field(&p.Status).Eq(models.ProductStatusActive)).
			DehydratedWhenHidden(),
	)
}

//#endregion forms/expressions/6
