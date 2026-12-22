package admin

//#region getting-started/tutorial-orders/view-page-5
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderItemsManager is what a customer ordered, under the order: the team
// reads the lines on the order's View page, and adds, changes or removes one
// on its edit page when the customer calls.
func OrderItemsManager() *halogen.RelationManager[models.Order, models.OrderItem, models.User] {
	return panels.NewRelationManager(func(o *models.Order) *[]models.OrderItem { return &o.Items }).
		Title("Items").
		Icon(schema.IconPackage).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, "name").
					Label("Product").
					Searchable().
					Required(),
				form.NewTextInput(&i.Quantity).Required().MinValue(1).Default(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewRelationshipTextColumn(&i.Product, "name").Label("Product"),
				table.NewTextColumn(&i.Quantity).Numeric(0),
				table.NewTextColumn(&i.UnitPrice).Money("USD"),
			)
		})
}

//#endregion getting-started/tutorial-orders/view-page-5
