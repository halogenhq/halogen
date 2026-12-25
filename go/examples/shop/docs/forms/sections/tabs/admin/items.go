package admin

//#region forms/sections/tabs-8
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ItemsTabForm counts an order's items on their tab as the user adds and
// removes them.
func ItemsTabForm(o *models.Order) *form.Form {
	return form.New(form.NewTabs().Tab(
		form.NewTab("Items").
			BadgeCount(&o.Items).
			Schema(form.NewHasManyRepeater(&o.Items).Schema(func(i *models.OrderItem) []form.Component {
				return []form.Component{
					form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Label("Product").Required(),
					form.NewTextInput(&i.Quantity).Required(),
					form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
				}
			})),
	))
}

//#endregion forms/sections/tabs-8
