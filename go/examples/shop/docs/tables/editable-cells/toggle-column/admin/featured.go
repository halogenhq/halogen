package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/editable-cells/toggle-column-4

// Featured marks products on the home page with a star.
func Featured(p *models.Product) *table.ToggleColumn {
	return table.NewToggleColumn(&p.Featured).
		OnIcon(schema.IconStar).
		OffIcon(schema.IconEyeOff)
}

//#endregion tables/editable-cells/toggle-column-4

//#region tables/editable-cells/toggle-column-colors

// FeaturedColors shows products off the home page in red.
func FeaturedColors(p *models.Product) *table.ToggleColumn {
	return table.NewToggleColumn(&p.Featured).
		OnColor(schema.ColorSuccess).
		OffColor(schema.ColorDanger)
}

//#endregion tables/editable-cells/toggle-column-colors
