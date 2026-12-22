// Package admin holds the product switches for "ToggleColumn".
package admin

//#region tables/editable-cells/toggle-column-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lets admins feature a product on the home page.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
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
				form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewToggleColumn(&p.Featured).Label("On the home page"),
			)
		})
}

//#endregion tables/editable-cells/toggle-column-1

//#region tables/editable-cells/toggle-column-4

// Featured marks products on the home page with a star.
func Featured(p *models.Product) *table.ToggleColumn {
	return table.NewToggleColumn(&p.Featured).
		OnIcon(schema.IconStar).
		OnColor(schema.ColorWarning).
		OffIcon(schema.IconEyeOff)
}

//#endregion tables/editable-cells/toggle-column-4

//#region tables/editable-cells/toggle-column-5

// Confirmed waits for the save before moving the switch.
func Confirmed(p *models.Product) *table.ToggleColumn {
	return table.NewToggleColumn(&p.Featured).WithoutOptimistic()
}

//#endregion tables/editable-cells/toggle-column-5

//#region tables/editable-cells/toggle-column-6

// Current locks the switch on archived products.
func Current(p *models.Product) *table.ToggleColumn {
	return table.NewToggleColumn(&p.Featured).DisabledFunc(func(product *models.Product) bool {
		return product.Status == models.ProductStatusArchived
	})
}

//#endregion tables/editable-cells/toggle-column-6

var panels = halogen.For[models.User]()
