package admin

//#region resources/relation-managers/nested-resources-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderItems lists the lines of an order.
func OrderItems(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.OrderItem, models.User] {
	return panels.NewResource[models.OrderItem]().
		ParentResource(orders, func(i *models.OrderItem) **models.Order { return &i.Order }).
		NavigationLabel("Items").
		Policy(halogen.Policy[models.OrderItem, models.User]{
			ViewAny: policies.ViewAnyOrderItems,
			Create:  policies.CreateOrderItem,
			Update:  policies.UpdateOrderItem,
			Delete:  policies.DeleteOrderItem,
		}).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, "name").
					Label("Product").
					Searchable().
					Required(),
				form.NewTextInput(&i.Quantity).Required().MinValue(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewRelationshipTextColumn(&i.Product, "name").Label("Product"),
				table.NewTextColumn(&i.Quantity).Numeric(0),
				table.NewTextColumn(&i.UnitPrice).Label("Each").Money("USD"),
			)
		})
}

//#endregion resources/relation-managers/nested-resources-1
