package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

var panels = halogen.For[models.User]()

//#region forms/select/6

// FeaturedForm chooses Yes or No for whether the home page features the
// product.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(form.NewSelect(&p.Featured).Boolean())
}

//#endregion forms/select/6
