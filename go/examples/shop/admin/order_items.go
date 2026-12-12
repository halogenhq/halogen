package admin

//#region tutorial/view-page/4
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderItems is the orders' lines: which product, how many of it and the
// price the customer paid for each, on which order. The team reaches them
// under their order, so they have no place in the navigation.
func OrderItems() *halogen.Resource[models.OrderItem, models.User] {
	return halogen.NewResource[models.OrderItem, models.User]().
		WithoutNavigation().
		Policy(halogen.Policy[models.OrderItem, models.User]{
			ViewAny: policies.ViewAnyOrderItems,
			Create:  policies.CreateOrderItem,
			Update:  policies.UpdateOrderItem,
			Delete:  policies.DeleteOrderItem,
		}).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.OrderID).
					Relationship(&i.Order, "number").
					Label("Order").
					Searchable().
					Required(),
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
				table.NewRelationshipTextColumn(&i.Order, "number").Label("Order").Prefix("#"),
				table.NewRelationshipTextColumn(&i.Product, "name").Label("Product"),
				table.NewTextColumn(&i.Quantity).Numeric(0).Summarize(table.NewSum(), table.NewAverage()),
				table.NewTextColumn(&i.UnitPrice).Money("USD"),
			)
		})
}

//#endregion tutorial/view-page/4
