package admin

//#region tables/planner/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products puts the sale of each product in the row of its category.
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
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).Required(),
				form.NewDateTimePicker(&p.SaleStartsAt),
				form.NewDateTimePicker(&p.SaleEndsAt),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
				table.NewTextColumn(&p.SaleStartsAt).DateTime(),
			).Planner(table.NewPlanner(&p.SaleStartsAt).
				End(&p.SaleEndsAt).
				Relationship(&p.Category, &p.Category.Name).
				DefaultView(schema.PlannerViewWeek))
		})
}

//#endregion tables/planner/1

var panels = halogen.For[models.User]()
