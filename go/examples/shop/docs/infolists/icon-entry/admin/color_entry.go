package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// ColorsInfolist shows the colors a product comes in.
func ColorsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/color-entry-1
		entries.NewColorEntry(&p.Colors),
		//#endregion infolists/icon-entry/color-entry-1
	)
}

// CopyableColorsInfolist copies the colors and lets them wrap.
func CopyableColorsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/color-and-progress-entries/copyable
		entries.NewColorEntry(&p.Colors).Copyable().Wrap(),
		//#endregion infolists/color-and-progress-entries/copyable
	)
}
