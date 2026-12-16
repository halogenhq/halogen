package admin

//#region layouts/section-and-fieldset/15
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// OrderCustomerForm writes an order and the customer who placed it in one
// save.
func OrderCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Prefix("#").Required().Unique(),
		form.NewGroup().Columns(2).Relationship(&o.Customer, func(c *models.Customer) []form.Component {
			return []form.Component{
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel().MaxLength(32),
			}
		}),
	)
}

//#endregion layouts/section-and-fieldset/15
