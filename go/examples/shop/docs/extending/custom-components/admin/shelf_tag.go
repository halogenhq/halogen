package admin

//#region extending/custom-components/13
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ShelfTagProps is what the shelf tag receives besides its slots.
type ShelfTagProps struct {
	// Currency is the one the tag prints its prices in.
	Currency string `json:"currency"`
}

// ShelfTag returns a card shaped as the tag on the shop's shelves, around
// components.
func ShelfTag(props ShelfTagProps, components ...form.Component) *form.CustomLayout {
	return form.NewCustomLayout("ShelfTag", components...).Props(props)
}

// PricesForm frames a product's prices in the tag.
func PricesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		ShelfTag(ShelfTagProps{Currency: "USD"},
			form.NewTextInput(&p.Price).Prefix("$").Required(),
			form.NewTextInput(&p.SalePrice).Prefix("$"),
		).
			ColumnSpan(1).
			HiddenOn(schema.OperationView),
	)
}

//#endregion extending/custom-components/13
