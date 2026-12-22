package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// SpecificationsInfolist shows a product's specifications.
func SpecificationsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/key-value-entry-1
		entries.NewKeyValueEntry(&p.Specifications),
		//#endregion infolists/icon-entry/key-value-entry-1
	)
}

// DetailedSpecificationsInfolist names both headings.
func DetailedSpecificationsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/key-value-entry-4
		entries.NewKeyValueEntry(&p.Specifications).
			KeyLabel("Specification").
			ValueLabel("Detail"),
		//#endregion infolists/icon-entry/key-value-entry-4
	)
}
