// Package factories holds the product factory of the Go edition's page
// "Build your first resource" (docs/go/getting-started/quickstart.md).
package factories

import (
	"strings"

	"go.laravel.com/factory"

	"shop/docs/getting-started/quickstart/models"
)

//#region getting-started/quickstart/4

// Product makes a product with none in stock, so a test may delete it.
var Product = factory.New(func(fake *factory.Faker) models.Product {
	return models.Product{
		Name:  fake.Words(3),
		SKU:   "SKU-" + strings.ToUpper(fake.Unique().Alphanumeric(6)),
		Price: fake.Decimal(5, 500, 2),
	}
})

//#endregion getting-started/quickstart/4
