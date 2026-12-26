package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/search/13

// NumberOrNotes finds an order by its whole number or any part of its notes.
func NumberOrNotes(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		SearchPlaceholder("Search by order number or note").
		SearchFunc(numberOrNotes)
}

func numberOrNotes(_ context.Context, query *model.Builder[models.Order], _ *models.User, search string) (*model.Builder[models.Order], error) {
	return query.WhereEq("number", search).OrWhereLike("notes", "%"+search+"%", false), nil
}

//#endregion tables/search/13
