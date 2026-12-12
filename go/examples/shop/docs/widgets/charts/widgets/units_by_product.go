package widgets

//#region widgets/charts/8
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// UnitsByProduct is the units of each product that the shop has sold.
type UnitsByProduct struct{}

func (UnitsByProduct) Heading(*widgets.Context[models.User, struct{}]) string {
	return "Units sold"
}

func (UnitsByProduct) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	items := c.Scope(model.Query[models.OrderItem]())
	products, err := widgets.Sum(items, func(i *models.OrderItem) *int32 { return &i.Quantity }).
		Partition(ctx, func(i *models.OrderItem) **models.Product { return &i.Product }, "name")
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Horizontal().Partition("Units", products), nil
}

//#endregion widgets/charts/8
