// Package admin holds the product checkboxes for "CheckboxColumn".
package admin

//#region tables/editable-cells/checkbox-column-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products puts a checkbox beside each product for its place on the home page.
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
				form.NewCheckbox(&p.Featured),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewCheckboxColumn(&p.Featured).Label("Featured"),
			)
		})
}

//#endregion tables/editable-cells/checkbox-column-1

//#region tables/editable-cells/checkbox-column-3

// Confirmed waits for the save before showing the check.
func Confirmed(p *models.Product) *table.CheckboxColumn {
	return table.NewCheckboxColumn(&p.Featured).WithoutOptimistic()
}

//#endregion tables/editable-cells/checkbox-column-3

//#region tables/editable-cells/checkbox-column-4

// Published locks the checkbox while the product is a draft.
func Published(p *models.Product) *table.CheckboxColumn {
	return table.NewCheckboxColumn(&p.Featured).DisabledFunc(func(product *models.Product) bool {
		return product.Status == models.ProductStatusDraft
	})
}

//#endregion tables/editable-cells/checkbox-column-4

var panels = halogen.For[models.User]()
