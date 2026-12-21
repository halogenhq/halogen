package admin

//#region infolists/icon-entry/7
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// AddressesInfolist marks the customer's primary address with a check and
// the others with a gray cross.
func AddressesInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Label("Addresses").
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&a.Label),
					entries.NewIconEntry(&a.Primary).FalseColor(schema.ColorGray),
				}
			}).
			ColumnSpanFull(),
	)
}

//#endregion infolists/icon-entry/7

//#region infolists/icon-entry/11

// ContactChannelsInfolist sets the layout for a list of icons.
func ContactChannelsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewIconEntry(&c.ContactChannels).Wrap())
}

//#endregion infolists/icon-entry/11
