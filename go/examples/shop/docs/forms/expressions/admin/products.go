package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region forms/expressions/2

// FeaturedForm offers the home page's spot to an active product in stock.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewTextInput(&p.Stock),
		form.NewToggle(&p.Featured).VisibleWhen(
			form.Field(&p.Status).Eq(models.ProductStatusActive).
				And(form.Field(&p.Stock).Gt(0)),
		),
	)
}

//#endregion forms/expressions/2

//#region forms/expressions/5

// Products is the catalog, whose form warns while the stock runs low and
// offers the home page's spot to an active product alone.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
				form.NewTextInput(&p.Stock).MinValue(0).Default(0).Suffix("units"),
				form.NewCallout("Running low").
					Description("Fewer than 10 units are left. Reorder before they run out.").
					Status(schema.StatusWarning).
					VisibleWhen(form.Field(&p.Stock).Lt(10)),
				form.NewGroup().
					VisibleWhen(form.Field(&p.Status).Eq(models.ProductStatusActive)).
					Schema(form.NewToggle(&p.Featured)),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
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
