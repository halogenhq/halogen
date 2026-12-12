package admin

//#region infolists/repeatable-entry/4
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// AddressesInfolist shows a customer's addresses as cards, two beside each
// other.
func AddressesInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Label("Addresses").
			Placeholder("No addresses").
			Grid(2).
			Columns(2).
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&a.Label).HiddenLabel().Weight(schema.FontWeightMedium),
					entries.NewIconEntry(&a.Primary).
						Boolean().
						Labels(table.ValueLabel(true, "Primary"), table.ValueLabel(false, "Other")).
						IconOnly(),
					entries.NewTextEntry(&a.Street).ColumnSpanFull(),
					entries.NewTextEntry(&a.City),
					entries.NewTextEntry(&a.Country),
				}
			}).
			ColumnSpanFull(),
	)
}

//#endregion infolists/repeatable-entry/4
