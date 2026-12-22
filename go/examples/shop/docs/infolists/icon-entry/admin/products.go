// Package admin holds the samples of docs/infolists for the icon, image, color,
// progress, code and key-value entries.
package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// FeaturedLabelsInfolist names what the check and the cross mean.
func FeaturedLabelsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/1
		entries.NewIconEntry(&p.Featured).
			Boolean().
			Labels(
				table.ValueLabel(true, "On the home page"),
				table.ValueLabel(false, "Not featured"),
			),
		//#endregion infolists/icon-entry/1
	)
}

// FeaturedInfolist shows whether the home page features a product as a
// check or a cross.
func FeaturedInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/4
		entries.NewIconEntry(&p.Featured).Boolean(),
		//#endregion infolists/icon-entry/4
	)
}

// StarredInfolist shows a featured product as a star and any other as a
// dash.
func StarredInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/5
		entries.NewIconEntry(&p.Featured).TrueIcon(schema.IconStar).FalseIcon(schema.IconMinus),
		//#endregion infolists/icon-entry/5
	)
}

//#region infolists/icon-entry/6

// InfoFeaturedInfolist shows a featured product's check in the info color.
func InfoFeaturedInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&p.Featured).TrueColor(schema.ColorInfo),
	)
}

//#endregion infolists/icon-entry/6

//#region infolists/icon-entry/9

// FeaturedIconInfolist shows a featured product's check without its label
// beside it.
func FeaturedIconInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&p.Featured).Boolean().IconOnly(),
	)
}

//#endregion infolists/icon-entry/9

// MediumFeaturedInfolist draws the featured flag's icon at the medium size.
func MediumFeaturedInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/10
		entries.NewIconEntry(&p.Featured).Boolean().Size(schema.IconSizeMD),
		//#endregion infolists/icon-entry/10
	)
}

// RedCrossInfolist shows a red cross for a product off the home page.
func RedCrossInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/7
		entries.NewIconEntry(&p.Featured).FalseColor(schema.ColorDanger),
		//#endregion infolists/icon-entry/7
	)
}
