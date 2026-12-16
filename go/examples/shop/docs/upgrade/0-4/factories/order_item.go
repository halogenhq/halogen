package factories

//#region upgrade/0-4/factory
import (
	"go.laravel.com/factory"

	"shop/models"
)

// OrderItem makes one line with its own order and product.
var OrderItem = factory.New(func(fake *factory.Faker) models.OrderItem {
	return models.OrderItem{Quantity: 1, UnitPrice: fake.Decimal(5, 500, 2)}
}).For(Order).For(Product)

//#endregion upgrade/0-4/factory
