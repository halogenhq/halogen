package admin

//#region infolists/icon-entry/key-value-entry-1
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// SpecificationsInfolist shows a product's specifications as a table of
// keys and values.
func SpecificationsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewKeyValueEntry(&p.Specifications).
			KeyLabel("Specification").
			Placeholder("No specifications").
			ColumnSpanFull(),
	)
}

//#endregion infolists/icon-entry/key-value-entry-1

// DetailedSpecificationsInfolist heads the specifications' values as their
// details.
func DetailedSpecificationsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/key-value-entry-4
		entries.NewKeyValueEntry(&p.Specifications).
			KeyLabel("Specification").
			ValueLabel("Detail"),
		//#endregion infolists/icon-entry/key-value-entry-4
	)
}
