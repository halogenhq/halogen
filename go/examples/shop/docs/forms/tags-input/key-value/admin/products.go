// Package admin holds the samples of the page "KeyValue"
// (docs/forms/tags-input.md) that a panel's package holds.
package admin

//#region forms/tags-input/key-value-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form ends in the specifications table of a
// product's store page.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).Required().Unique(),
				form.NewTextInput(&p.SKU).Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Required(),
				form.NewKeyValue(&p.Specifications).
					KeyLabel("Specification").
					KeyPlaceholder("Weight").
					ValuePlaceholder("250 g").
					ColumnSpanFull(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/tags-input/key-value-1

//#region forms/tags-input/key-value-3

// FixedSpecificationsForm lets the user change the values of a product's
// specifications, but not which specifications it lists.
func FixedSpecificationsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications).
			WithoutAdding().
			WithoutDeleting().
			WithoutEditingKeys(),
	)
}

//#endregion forms/tags-input/key-value-3

//#region forms/tags-input/key-value-support-hours

// SupportHoursForm lists when the support team answers, day by day, in the
// order that the team gives the rows.
func SupportHoursForm(s *models.Setting) *form.Form {
	return form.New(
		form.NewKeyValue(&s.SupportHours).
			KeyLabel("Days").
			ValueLabel("Hours").
			ReorderableWithButtons(),
	)
}

//#endregion forms/tags-input/key-value-support-hours

var panels = halogen.For[models.User]()
