// Package factories holds the product factory of the page "Build your first
// resource" (docs/getting-started/tutorial.md).
package factories

import (
	"strings"

	"go.laravel.com/factory"

	"shop/docs/getting-started/tutorial/quickstart/models"
)

//#region getting-started/tutorial/quickstart-4

// Product makes a product with none in stock, so a test may delete it.
var Product = factory.New(func(fake *factory.Faker) models.Product {
	return models.Product{
		Name:  fake.Words(3),
		SKU:   "SKU-" + strings.ToUpper(fake.Unique().Alphanumeric(6)),
		Price: fake.Decimal(5, 500, 2),
	}
})

//#endregion getting-started/tutorial/quickstart-4
