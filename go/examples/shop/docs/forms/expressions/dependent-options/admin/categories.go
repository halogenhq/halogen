package admin

//#region forms/expressions/dependent-options-2
import (
	"context"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Subcategories returns the categories under the parent, by name.
func Subcategories(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
	categories, err := model.Query[models.Category]().
		WhereEq("parent_id", parents[0]).
		OrderBy("name").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, len(categories))
	for i, category := range categories {
		options[i] = schema.SelectOption{Value: strconv.FormatInt(category.ID, 10), Label: category.Name}
	}

	return options, nil
}

//#endregion forms/expressions/dependent-options-2
