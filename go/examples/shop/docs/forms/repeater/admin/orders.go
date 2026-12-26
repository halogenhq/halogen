package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ItemsForm writes the order's lines, each a record of its own.
func ItemsForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/repeater/28
		form.NewHasManyRepeater(&o.Items).
			Schema(func(i *models.OrderItem) []form.Component {
				return []form.Component{
					form.NewSelect(&i.ProductID).
						Relationship(&i.Product, &i.Product.Name).
						Label("Product").
						Searchable().
						Required(),
					form.NewTextInput(&i.Quantity).Required().MinValue(1),
					form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
				}
			}).
			Table(
				form.NewTableColumn("Product").MarkAsRequired(),
				form.NewTableColumn("Quantity").MarkAsRequired().Width("8rem"),
				form.NewTableColumn("Unit price").MarkAsRequired().Width("10rem"),
			).
			Label("Items").
			AddActionLabel("Add item"),
		//#endregion forms/repeater/28
	)
}
