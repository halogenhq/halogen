package factories

//#region tutorial/view-page/3
import (
	"go.laravel.com/factory"

	"shop/models"
)

// OrderItem makes one line with its own order and product.
var OrderItem = factory.New(func(fake *factory.Faker) models.OrderItem {
	return models.OrderItem{Quantity: 1, UnitPrice: fake.Decimal(5, 500, 2)}
}).For("order", Order).For("product", Product)

//#endregion tutorial/view-page/3
