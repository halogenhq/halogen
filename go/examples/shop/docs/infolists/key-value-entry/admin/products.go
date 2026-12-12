// Package admin holds the samples of the Go edition's page "KeyValueEntry"
// (docs/go/infolists/key-value-entry.md) that a panel's package holds.
package admin

//#region infolists/key-value-entry/1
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

//#endregion infolists/key-value-entry/1

// DetailedSpecificationsInfolist heads the specifications' values as their
// details.
func DetailedSpecificationsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/key-value-entry/4
		entries.NewKeyValueEntry(&p.Specifications).
			KeyLabel("Specification").
			ValueLabel("Detail"),
		//#endregion infolists/key-value-entry/4
	)
}
