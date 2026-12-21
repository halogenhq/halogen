package factories

//#region getting-started/tutorial-orders/view-page-3
import (
	"go.laravel.com/factory"

	"shop/models"
)

// OrderItem makes one line with its own order and product.
var OrderItem = factory.New(func(fake *factory.Faker) models.OrderItem {
	return models.OrderItem{Quantity: 1, UnitPrice: fake.Decimal(5, 500, 2)}
}).For(Order).For(Product)

//#endregion getting-started/tutorial-orders/view-page-3
