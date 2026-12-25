package admin

//#region tables/calendar/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products puts each product on the day that its sale starts.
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
				form.NewDateTimePicker(&p.SaleStartsAt),
				form.NewDateTimePicker(&p.SaleEndsAt),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
				table.NewTextColumn(&p.SaleStartsAt).DateTime(),
			).Calendar(table.NewCalendar(&p.SaleStartsAt))
		})
}

//#endregion tables/calendar/1

var panels = halogen.For[models.User]()
