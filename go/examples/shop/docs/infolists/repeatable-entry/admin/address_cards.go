package admin

//#region infolists/repeatable-entry/addresses
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// AddressCardsInfolist shows each of a customer's addresses in a card.
func AddressCardsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&a.Label),
					entries.NewTextEntry(&a.Street),
				}
			}),
	)
}

//#endregion infolists/repeatable-entry/addresses
