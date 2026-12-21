package factories

//#region getting-started/tutorial-orders/customers-2
import (
	"go.laravel.com/factory"

	"shop/models"
)

// Customer makes a customer in the United States.
var Customer = factory.New(func(fake *factory.Faker) models.Customer {
	return models.Customer{
		Name:    fake.Name(),
		Email:   fake.Unique().Email(),
		Country: "United States",
	}
})

//#endregion getting-started/tutorial-orders/customers-2
