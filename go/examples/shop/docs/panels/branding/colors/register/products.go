package admin

//#region panels/branding/colors-5
import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// teal is the color that the panel registers beside its own.
var teal = schema.CustomColor("teal")

// FeaturedTable shows a featured product's check in teal.
func FeaturedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewIconColumn(&p.Featured).TrueColor(teal),
	)
}

//#endregion panels/branding/colors-5
