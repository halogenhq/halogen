// Package admin holds the samples of the Go edition's page "Wizard"
// (docs/go/layouts/wizard.md) that a panel's package holds.
package admin

//#region layouts/wizard/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose form takes an order in three steps.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			items := form.NewHasManyRepeater(&o.Items).
				Schema(func(i *models.OrderItem) []form.Component {
					return []form.Component{
						form.NewSelect(&i.ProductID).Relationship(&i.Product, "name").Required(),
						form.NewTextInput(&i.Quantity).Required().MinValue(1),
						form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
					}
				}).
				Table(
					form.NewTableColumn("Product"),
					form.NewTableColumn("Quantity").Width("8rem"),
					form.NewTableColumn("Unit price").Width("10rem"),
				).
				MinItems(1)

			return form.New(form.NewWizard().
				SkippableOn(schema.OperationEdit).
				SubmitLabel("Place order").
				Step(form.NewStep("Customer").
					Description("Who the order is for, and where it ships.").
					Icon(schema.IconUser).
					Schema(
						form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Searchable().Required(),
						form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
					)).
				Step(form.NewStep("Items").Icon(schema.IconPackage).Schema(items)).
				Step(form.NewStep("Review").
					Icon(schema.IconReceipt).
					Columns(2).
					Schema(
						form.NewTextInput(&o.Number).Prefix("#").Required().Unique(),
						form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
						form.NewDateTimePicker(&o.PlacedAt).Required(),
						form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
					)))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion layouts/wizard/1

var panels = halogen.For[models.User]()
