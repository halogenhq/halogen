package admin

//#region realtime/collaborative-editing/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Products lets the admins write a product's description together, until
// the product is archived.
func Products() *halogen.Resource[models.Product, models.User] {
	return shopProducts().
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...),
				form.NewRichEditor(&p.Description).
					Collaborative().
					DisabledWhen(form.Field(&p.Status).Eq(models.ProductStatusArchived)).
					ColumnSpanFull(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion realtime/collaborative-editing/3
