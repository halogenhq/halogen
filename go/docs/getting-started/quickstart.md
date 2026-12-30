# Quickstart

Add a product list and form to your panel, from the database table to a passing test.

## Introduction

In this guide you add products to a panel. Your team will be able to list, search, create, edit and delete them. You need an application with [Halogen installed](installation.md) and no `products` table.

If you would rather build a whole store, start with the [tutorial](../tutorial/catalog.md). It has a products table of its own, so use a separate application for it.

## Creating the model

First, create a migration for the products table:

```sh
laravel make:migration create_products_table
```

Keep the filename that the command gives you and its entry in `database/migrations/migrations.go`, and describe the table:

```go title="database/migrations/2026_12_10_090000_create_products_table.go"
import (
	"context"

	"go.laravel.com/schema"
)

func createProductsTable(ctx context.Context) error {
	return schema.Create(ctx, "products", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("sku").Length(32).Unique()
		table.Decimal("price", 10, 2)
		table.Integer("stock").Default(0)
		table.Timestamps()
	})
}

```

Then run it:

```sh
laravel migrate
```

Next, write the model and a factory, which your test will use to make products:

```go title="models/product.go"
import (
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"
)

// Product is something the shop sells.
type Product struct {
	model.Model

	ID   int64  `json:"id"`
	Name string `json:"name"`
	// SKU is the stock-keeping unit that the warehouse labels the product
	// with.
	SKU   string          `json:"sku"`
	Price numeric.Decimal `json:"price"`
	// Stock is the units on the shelf, none unless a write sets it.
	Stock     int       `json:"stock" db:",default"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

```

```go title="database/factories/product.go"

// Product makes a product with none in stock, so a test may delete it.
var Product = factory.New(func(fake *factory.Faker) models.Product {
	return models.Product{
		Name:  fake.Words(3),
		SKU:   "SKU-" + strings.ToUpper(fake.Unique().Alphanumeric(6)),
		Price: fake.Decimal(5, 500, 2),
	}
})

```

The factory file imports `strings`, `go.laravel.com/factory` and your `models` package.

## Generating the resource

A [resource](../resources/index.md) gives a model its pages in the panel. The command reads your model and its table, and writes the fields and columns for you. It leaves out of the form what a user never fills in, such as the ID and the dates:

```sh
laravel make:halogen-resource Product
```

The command writes the resource in `admin/products.go` and a test, and adds `Resources(Products())` to the panel in `admin/panel.go`. The model has no policy, so the command asks who may manage the products and writes the answer in `policies/product.go`. Choose **Everyone who may open the panel**.

Start your application with `laravel dev`, open `/admin` and choose **Products**. The list is empty, and the form already works.

## Changing the form

Change the generated form so that the price has a dollar sign, the stock has a unit and neither can be negative:

```go title="admin/products.go" preview="An empty form with a name, an SKU, a price with a dollar sign and a stock field with a units suffix."

func productForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
		form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
		form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
	)
}

```

Each field comes from the model. `&p.Price` points to a decimal, so Halogen accepts only numbers and keeps every digit as it was typed. A user who saves the form without a price sees an error under that field.

[Forms](../forms/index.md) lists the other fields you may use.

## Changing the table

Next, decide what the list shows. This table puts the SKU under the name, formats the price and lets your team sort and search:

```go title="admin/products.go" preview="A list of three products with the SKU under each name, prices in dollars and the units in stock."

func productTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
		table.NewTextColumn(&p.Price).Money("USD").Sortable(),
		table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
	)
}

```

Create a product called "Desk Lamp" with the SKU `LAMP-01`, a price of 25 and 5 in stock. Then try a second product with the same SKU. The form keeps what you typed and says that the SKU is taken.

## Choosing who may do what

A resource asks its [policy](../users/policies.md) before every page and every change. Yours says yes to everything. Change it so that a product can only be deleted once it has sold out:

```go title="policies/product.go"

// DeleteProduct lets every panel user delete a product that has sold out.
func DeleteProduct(product *models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if product.Stock == 0 {
			return nil
		}

		return auth.Deny("Sell out a product before you delete it.")
	}
}

```

Open the row menu of the desk lamp. **Delete** is missing, because the policy refuses it. Edit the lamp, set its stock to 0, and **Delete** is there.

The policy is also asked when a request arrives, so nobody can delete the product by calling its address.

## Running the test

The generated test opens the list and the form, and creates, edits and deletes a product. It also keeps a snapshot of the form and table, so a later change to them shows up in review:

```go title="admin/products_test.go"
import (
	"context"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

// TestProductsPassTheSmokeTest lists, creates, edits and deletes
// products as a user whom the policy allows everything.
func TestProductsPassTheSmokeTest(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	// Pass the users whom the policy denies after the create function, such
	// as a member of the staff, once it denies anyone.
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Products(), &user, func(ctx context.Context) (*models.Product, error) {
		record, err := factories.Product.Create(ctx)
		return &record, err
	})
}

// TestProductsKeepTheirSchema keeps what a user sees of the products'
// form and table in testdata/snapshots/products.user.json.
func TestProductsKeepTheirSchema(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Products(), &user, "user")
}

```

Keep the import paths that the command wrote, because they name your own module.

Run it:

```sh
go test ./admin -run TestProducts
```

The first run writes the snapshot to `admin/testdata/snapshots/products.user.json` and fails, so that you look at it. Run the test again and it passes. Commit the snapshot with your code.

## Next steps

- The [tutorial](../tutorial/catalog.md) builds a store with photos, categories, orders and a dashboard.
- [Fields](../forms/fields.md) and [Columns](../tables/columns.md) explain what every field and column can do.
- [How It Works](how-it-works.md) follows a request through the panel.
