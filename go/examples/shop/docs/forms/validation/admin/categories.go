package admin

import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/validation/prohibits

// CoverForm shows a category with a color or an image, never both.
func CoverForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Prohibits(&c.Image),
		form.NewFileUpload(&c.Image).Image(),
	)
}

//#endregion forms/validation/prohibits

//#region forms/validation/3

// ReservedSlugForm refuses the names of the store's own paths.
func ReservedSlugForm(c *models.Category) *form.Form {
	return form.New(form.NewTextInput(&c.Slug).Required().NotOneOf("cart", "checkout", "search", "admin"))
}

//#endregion forms/validation/3

//#region forms/validation/unique-in-where

// DistinctSlugForm refuses the slug of an active product.
func DistinctSlugForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTextInput(&c.Slug).UniqueInWhere(
			func(p *models.Product) *string { return &p.Slug },
			func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
				return query.WhereEq("status", models.ProductStatusActive)
			},
		),
	)
}

//#endregion forms/validation/unique-in-where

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
