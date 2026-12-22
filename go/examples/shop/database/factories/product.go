package factories

//#region getting-started/tutorial/products-5
import (
	"strings"

	"go.laravel.com/factory"

	"shop/models"
)

// Category makes a shelf at the top of the catalog.
var Category = factory.New(func(fake *factory.Faker) models.Category {
	return models.Category{
		Name: fake.Words(2),
		Slug: fake.Unique().Slug(),
	}
})

// Product makes a draft product, none in stock, on a shelf of its own.
var Product = factory.New(func(fake *factory.Faker) models.Product {
	return models.Product{
		Name:  fake.Words(3),
		Slug:  fake.Unique().Slug(),
		SKU:   "SKU-" + strings.ToUpper(fake.Unique().Alphanumeric(6)),
		Price: fake.Decimal(5, 500, 2),
	}
}).For(Category)

//#endregion getting-started/tutorial/products-5
