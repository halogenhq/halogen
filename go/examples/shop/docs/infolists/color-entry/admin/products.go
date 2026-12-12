// Package admin holds the sample of the Go edition's page "ColorEntry"
// (docs/go/infolists/color-entry.md) that a panel's package holds.
package admin

//#region infolists/color-entry/1
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// ColorsInfolist shows the colors a product comes in as swatches, with a
// button that copies them.
func ColorsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewColorEntry(&p.Colors).
			Placeholder("One color only").
			Copyable().
			Wrap(),
	)
}

//#endregion infolists/color-entry/1
