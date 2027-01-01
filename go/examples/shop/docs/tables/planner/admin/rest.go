package admin

//#region tables/planner/unavailable
import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// SalesAndRestTable shades the week after each sale.
func SalesAndRestTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Planner(table.NewPlanner(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Relationship(&p.Category, &p.Category.Name).
			DefaultView(schema.PlannerViewMonth).
			UnavailableFunc(restAfterSales))
}

// restAfterSales returns the week after each sale, when its category has no
// other.
func restAfterSales(ctx context.Context, categories []int64, from, until time.Time) ([]table.Unavailable[int64, time.Time], error) {
	const week = 7 * 24 * time.Hour
	products, err := model.Query[models.Product]().
		WhereIn("category_id", categories).
		Where("sale_ends_at", ">", from.Add(-week)).
		Where("sale_ends_at", "<", until).
		Get(ctx)
	if err != nil {
		return nil, err
	}
	rest := make([]table.Unavailable[int64, time.Time], len(products))
	for i, product := range products {
		ended := *product.SaleEndsAt
		rest[i] = table.Unavailable[int64, time.Time]{Row: product.CategoryID, Start: ended, End: ended.Add(week)}
	}

	return rest, nil
}

//#endregion tables/planner/unavailable
