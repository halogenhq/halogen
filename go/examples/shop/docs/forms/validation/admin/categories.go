package admin

import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/validation/3

// SlugForm takes a slug of lowercase letters and digits that names none of
// the store's own paths.
func SlugForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTextInput(&c.Slug).
			Required().
			Regex("^[a-z0-9]+(?:-[a-z0-9]+)*$").
			NotOneOf("cart", "checkout", "search", "admin"),
	)
}

//#endregion forms/validation/3

//#region forms/validation/4

// TopLevelNameForm keeps the names of the top-level categories apart.
func TopLevelNameForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).
			Required().
			MaxLength(255).
			UniqueWhere(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
				return query.WhereNull("parent_id")
			}).
			ValidationMessage(form.RuleKindUnique, "A top-level category has this :attribute."),
	)
}

//#endregion forms/validation/4
