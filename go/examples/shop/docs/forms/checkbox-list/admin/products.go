package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/checkbox-list/10

// TagsForm checks a product's tags among the first fifty, which a search
// box narrows.
func TagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManyCheckboxList(&p.Tags, "name").Columns(3).Searchable(),
	)
}

//#endregion forms/checkbox-list/10
