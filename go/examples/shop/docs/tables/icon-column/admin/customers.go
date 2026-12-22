package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers shows each preferred contact channel as a small icon.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(contactColumn(c))
		})
}

//#region tables/icon-column/15

func contactColumn(c *models.Customer) *table.IconColumn {
	return table.NewIconColumn(&c.ContactChannels).
		Label("Reach by").
		Icons(channelIcons()...).
		Size(schema.IconSizeSM)
}

// channelIcons are the icons of the contact channels.
func channelIcons() []schema.ValueIcon {
	icons := make([]schema.ValueIcon, 0, len(models.ContactChannels))
	for _, channel := range models.ContactChannels {
		icons = append(icons, table.ValueIcon(channel, channel.Icon()))
	}

	return icons
}

//#endregion tables/icon-column/15

//#region tables/icon-column/16

// ViaTable keeps the channels' column narrow, and wraps its large icons
// onto more lines.
func ViaTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewIconColumn(&c.ContactChannels).
			Label("Via").
			Icons(channelIcons()...).
			Size(schema.IconSize2XL).
			Width("1%").
			Wrap(),
	)
}

//#endregion tables/icon-column/16

// OrderedTable shows whether each customer has placed an order.
func OrderedTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		//#region tables/icon-column/17
		table.NewExistsIconColumn(&c.Orders).Label("Has ordered"),
		//#endregion tables/icon-column/17
	)
}
