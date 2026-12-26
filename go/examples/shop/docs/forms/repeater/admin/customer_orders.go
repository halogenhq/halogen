package admin

//#region forms/repeater/29
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// CustomerOrdersForm writes a customer's orders, and the lines of each.
func CustomerOrdersForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&c.Orders).
			Columns(2).
			Schema(func(o *models.Order) []form.Component {
				return []form.Component{
					form.NewTextInput(&o.Number).Required().MaxLength(20),
					form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
					form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
					form.NewDateTimePicker(&o.PlacedAt).Required(),
					form.NewHasManyRepeater(&o.Items).
						Schema(orderItemFields).
						ColumnSpanFull(),
				}
			}),
	)
}

func orderItemFields(i *models.OrderItem) []form.Component {
	return []form.Component{
		form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Label("Product").Required(),
		form.NewTextInput(&i.Quantity).Required().MinValue(1),
		form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
	}
}

//#endregion forms/repeater/29
