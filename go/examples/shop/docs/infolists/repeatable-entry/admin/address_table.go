package admin

//#region infolists/repeatable-entry/headings
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// AddressTableInfolist shows a customer's addresses in a table.
func AddressTableInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewIconEntry(&a.Primary).Boolean().IconOnly(),
					entries.NewTextEntry(&a.Label),
					entries.NewTextEntry(&a.Street),
				}
			}).
			Table(
				entries.NewTableColumn("Primary").HiddenHeaderLabel().Width("3rem"),
				entries.NewTableColumn("What the customer calls it").WrapHeader().Width("8rem"),
				entries.NewTableColumn("Street"),
			),
	)
}

//#endregion infolists/repeatable-entry/headings
