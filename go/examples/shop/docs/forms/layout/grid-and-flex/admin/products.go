package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/layout/grid-and-flex-2

// NameAndSKUForm gives the name two of the grid's three columns once the
// container is wide enough, and the SKU the third.
func NameAndSKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewGrid().Columns(3).Schema(
			form.NewTextInput(&p.Name).ResponsiveColumnSpan(
				schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSize2XL, schema.NewColumnSpan(2)),
			),
			form.NewTextInput(&p.SKU),
		),
	)
}

//#endregion forms/layout/grid-and-flex-2

//#region forms/layout/grid-and-flex-4

// SidebarForm keeps the status beside the details.
func SidebarForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFlex().From(schema.ContainerSizeMD).Schema(
			form.NewSection("Details").Schema(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextInput(&p.Price).Prefix("$").Required(),
			),
			form.NewSection("Status").WithoutGrow().Schema(form.NewToggle(&p.Featured)),
		),
	)
}

//#endregion forms/layout/grid-and-flex-4
