// Package admin holds the forms/relationship-select examples for Go Shop.
package admin

//#region forms/relationship-select/tree-selects-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories returns the shop's category resource.
func Categories() *Resource[models.Category] {
	return panels.NewResource[models.Category]().
		Simple().
		Policy(Policy[models.Category]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).Required().Unique(),
				form.NewTreeSelect(&c.ParentID, &c.Parent, "name", "parent_id").Label("Parent").IgnoreRecord(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/relationship-select/tree-selects-1

//#region forms/relationship-select/tree-selects-2

// Products returns the shop's product resource.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).DeriveFrom(&p.Name, schema.DeriveTransformSlug).Required().Unique(),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Label("Category").Required(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/relationship-select/tree-selects-2

//#region forms/relationship-select/tree-selects-3

// ExpandedCategories builds the product form.
func ExpandedCategories(p *models.Product) *form.Form {
	return form.New(
		form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").
			Label("Category").Expanded().Required(),
	)
}

//#endregion forms/relationship-select/tree-selects-3

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)
