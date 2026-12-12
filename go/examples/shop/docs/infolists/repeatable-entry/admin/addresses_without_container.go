package admin

//#region infolists/repeatable-entry/7
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// PlainAddressesInfolist lists a customer's addresses without a card
// around each.
func PlainAddressesInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Label("Addresses").
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&a.Label),
					entries.NewTextEntry(&a.Street),
				}
			}).
			WithoutContainer().
			ColumnSpanFull(),
	)
}

//#endregion infolists/repeatable-entry/7
