package factories

//#region getting-started/tutorial-orders/3
import (
	"strconv"
	"time"

	"go.laravel.com/factory"

	"shop/models"
)

// Order makes a pending order, placed in the last month, with a customer of
// its own. Its number is above the seed's orders, which run from 10001, as
// a test writes it beside them.
var Order = factory.New(func(fake *factory.Faker) models.Order {
	return models.Order{
		Number:          strconv.Itoa(fake.Unique().Number(20_000, 99_999)),
		Total:           fake.Decimal(10, 900, 2),
		ShippingCountry: fake.Country(),
		PlacedAt:        fake.Past(30 * 24 * time.Hour),
	}
}).For(Customer)

//#endregion getting-started/tutorial-orders/3
