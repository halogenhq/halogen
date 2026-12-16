// Package admin holds the orders resource of the Go edition's page "Resource
// definition" (docs/go/resources/definition.md).
package admin

//#region resources/definition/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, which the team ships from the list.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Version(func(o *models.Order) *int64 { return &o.LockVersion }).
		NavigationIcon(schema.IconShoppingCart).
		NavigationGroup("Sales").
		NavigationSort(1).
		MaxContentWidth(schema.WidthFull).
		GloballySearchableAttributes(func(o *models.Order) []any {
			return []any{
				&o.Number,
				halogen.GlobalSearchRelationship(&o.Customer, func(c *models.Customer) *string { return &c.Name }),
			}
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).
					Prefix("#").
					Required().
					MaxLength(20).
					Unique(),
				form.NewSelect(&o.CustomerID).
					Relationship(&o.Customer, "name").
					Searchable().
					Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Sortable().Searchable())
		})
}

//#endregion resources/definition/1

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)
