package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// CopyableColorsInfolist copies the colors and lets them wrap.
func CopyableColorsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/color-and-progress-entries/copyable
		entries.NewColorEntry(&p.Colors).Copyable().Wrap(),
		//#endregion infolists/color-and-progress-entries/copyable
	)
}
