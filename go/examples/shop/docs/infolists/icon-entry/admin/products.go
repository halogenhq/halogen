// Package admin holds the samples of the Go edition's page "IconEntry"
// (docs/go/infolists/icon-entry.md) that a panel's package holds.
package admin

//#region infolists/icon-entry/1
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// StatusInfolist shows a product's status and whether the home page
// features it as icons, each named for what it means.
func StatusInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&p.Status).
			Icons(statusIcons()...).
			Colors(statusColors()...).
			Labels(statusLabels()...),
		entries.NewIconEntry(&p.Featured).
			Boolean().
			Labels(table.ValueLabel(true, "On the home page"), table.ValueLabel(false, "Not featured")),
	)
}

// statusIcons are the icons of the product's statuses.
func statusIcons() []schema.ValueIcon {
	icons := make([]schema.ValueIcon, 0, len(models.ProductStatuses))
	for _, status := range models.ProductStatuses {
		icons = append(icons, table.ValueIcon(status, status.Icon()))
	}

	return icons
}

// statusColors are the colors of the product's statuses.
func statusColors() []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(models.ProductStatuses))
	for _, status := range models.ProductStatuses {
		colors = append(colors, table.ValueColor(status, status.Color()))
	}

	return colors
}

// statusLabels are the words of the product's statuses.
func statusLabels() []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, 0, len(models.ProductStatuses))
	for _, status := range models.ProductStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}

	return labels
}

//#endregion infolists/icon-entry/1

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
