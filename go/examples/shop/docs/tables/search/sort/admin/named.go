package admin

//#region tables/search/sort-3
import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// WaitingFirst lists the orders still to ship before the shipped ones,
// newest first when descending.
func WaitingFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Sortable(),
		table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
	).DefaultSortBy(
		table.NewNamedSort("waiting_first", table.SortDirectionDesc).QueryFunc(waitingFirst),
	)
}

func waitingFirst(query *model.Builder[models.Order], direction table.SortDirection) *model.Builder[models.Order] {
	if direction == table.SortDirectionDesc {
		return query.OrderByRaw("shipped_at is null desc").OrderByDesc("placed_at")
	}

	return query.OrderByRaw("shipped_at is null").OrderBy("placed_at")
}

//#endregion tables/search/sort-3

// Unordered declares the named sort without the function that orders by it,
// which the panel refuses at boot.
func Unordered(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		DefaultSortBy(table.NewNamedSort("waiting_first", table.SortDirectionDesc))
}
