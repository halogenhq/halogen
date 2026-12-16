package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// FeaturedTable shows whether the home page features each product as a
// check or a cross.
func FeaturedTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/icon-column/6
		table.NewIconColumn(&p.Featured).Boolean(),
		//#endregion tables/icon-column/6
	)
}

//#region tables/icon-column/7

// StarredTable gives a featured product a star in place of the check.
func StarredTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).TrueIcon(schema.IconStar))
}

//#endregion tables/icon-column/7

//#region tables/icon-column/8

// MinusTable shows a product that isn't featured as a minus.
func MinusTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).FalseIcon(schema.IconMinus))
}

//#endregion tables/icon-column/8

//#region tables/icon-column/9

// AmberCheckTable draws a featured product's check in the warning color.
func AmberCheckTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).TrueColor(schema.ColorWarning))
}

//#endregion tables/icon-column/9

//#region tables/icon-column/10

// GrayCrossTable mutes the cross of a product that isn't featured.
func GrayCrossTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).FalseColor(schema.ColorGray))
}

//#endregion tables/icon-column/10
