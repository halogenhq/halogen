package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/field-basics/15

// UnmarkedNameForm requires the category's name without marking its label.
func UnmarkedNameForm(c *models.Category) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Required().WithoutRequiredMark())
}

//#endregion forms/field-basics/15

//#region forms/fields/default-query

// LastPositionForm puts a new category after the others.
func LastPositionForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTextInput(&c.Position).DefaultFunc(func(ctx context.Context) (int32, error) {
			listed, err := model.Query[models.Category]().Count(ctx)
			return int32(listed) + 1, err
		}),
	)
}

//#endregion forms/fields/default-query
