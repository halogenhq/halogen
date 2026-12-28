# Testing and Shipping

Test the store as each role, check its database and put it on a server.

## Introduction

In the [last chapter](actions-and-dashboard.md) you finished the features of Shop. In this one you write its tests, check its database and put it on a server.

## Testing the store

You write four tests: the panel starts, each resource works, only open orders ship, and each role sees what it should.

Your application's tests are in the `tests` directory, and its `New` function starts the application with an empty database. In the samples, replace `shop/docs/getting-started/tutorial/admin` with the path of your own `admin` package. Start each file in `tests` with `package tests`.

### Checking that the panel starts

The installer wrote this test for you. It fails if two parts of the panel don't fit together:

```go title="admin/panel_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, Panel())
}

```

```sh
go test ./admin -run TestThePanelBoots
```

### Walking through every resource

`AssertResourceSmoke` opens the list, Create and Edit pages of a resource, and creates, edits and deletes a record as an admin. For the staff, it checks only that they are refused wherever the policy says no:

```go title="tests/smoke_test.go"

func create[M any](f *factory.Factory[M]) func(context.Context) (*M, error) {
	return func(ctx context.Context) (*M, error) {
		record, err := f.Create(ctx)
		return &record, err
	}
}

func TestResourceSmoke(t *testing.T) {
	client := New(t)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))

	halogentest.AssertResourceSmoke(t, client, "admin", admin.Products(), &owner, create(factories.Product), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Categories(), &owner, create(factories.Category), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Customers(), &owner, create(factories.Customer), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Orders(), &owner, create(factories.Order), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.OrderItems(), &owner, create(factories.OrderItem))
}

```

```sh
go test ./tests -run TestResourceSmoke
```

Both roles may change the items of an order, so that line names no staff. The test doesn't open the View page or try what the staff are allowed to do. [Testing Resources](../testing/resources.md) shows how to test those.

### Testing the shipping rule

You wrote the rule about shipping yourself, so test it too. This file ships a pending order, tries to ship a delivered one, and ships a selection that holds one of each. The address uses the order's number, and the test then finds the order by its ID:

```go title="tests/mark_as_shipped_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
)

func TestShipPending(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	response := halogentest.CallAction(browser, "/admin/orders/"+order.Number, "mark-as-shipped", nil)
	halogentest.AssertNotified(t, response, schema.StatusSuccess, "Order #"+order.Number+" shipped.")

	stored := client.Find[models.Order](order.ID)
	if stored.Status != models.OrderStatusShipped || stored.ShippedAt == nil {
		t.Fatalf("expected a shipment, got %s at %v", stored.Status, stored.ShippedAt)
	}
}

func TestShipDelivered(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusDelivered })
	halogentest.CallAction(client.ActingAs(&staff).Client, "/admin/orders/"+order.Number, "mark-as-shipped", nil).AssertForbidden()
}

func TestShipSelection(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order)
	delivered := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusDelivered })
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	keys := []any{pending.Number, delivered.Number}
	response := halogentest.CallBulkAction(browser, "/admin/orders", "mark-selected-as-shipped", keys, nil)
	halogentest.AssertNotified(t, response, schema.StatusWarning, "Mark as shipped: done for 1, skipped 1")

	for id, want := range map[int64]models.OrderStatus{
		pending.ID:   models.OrderStatusShipped,
		delivered.ID: models.OrderStatusDelivered,
	} {
		order := client.Find[models.Order](id)
		if order.Status != want {
			t.Errorf("order %s is %s, want %s", order.Number, order.Status, want)
		}
	}
}

```

```sh
go test ./tests -run TestShip
```

### Keeping an eye on what each role sees

A snapshot is a file that holds the form, the table and the actions of a resource, as one role sees them. If a change shows a field to the wrong role, the file changes too, and you see it in review:

```go title="tests/schema_test.go"

func TestOrderSchema(t *testing.T) {
	client := New(t)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))

	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &owner, owner.Role)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &staff, staff.Role)
}

```

```sh
go test ./tests -run TestOrderSchema
```

The user decides what the snapshot holds, and the role only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/testdata/snapshots/` and fails, so that you look at them. Run it again and it passes. Commit both files, and then run all your tests with `go test ./...`.

When you change the resource on purpose, the test fails once more and writes the new version for you to review. [Testing](../testing/index.md) explains the other checks you may write.

## Checking the database

The tests don't tell you whether the store will be fast. The [doctor](../production/health-checks.md) compares your panel with your real database, and names the columns that need an index:

```sh
laravel halogen:doctor
```

Counting a customer's orders gets slow without an index, and so does sorting products by price once the store has many. The doctor names the first kind right away, and the second when a table reaches 100,000 rows. Create a migration for both:

```sh
laravel make:migration index_the_lists_and_relations
```

Leave out any index that your database already has:

```go title="database/migrations/index_the_lists_and_relations.go"

// What halogen:doctor asks of the panel: the key of each relation, and each column that a list sorts by.
func indexTheListsAndRelations(ctx context.Context) error {
	for _, indexed := range []struct {
		table   string
		columns []string
	}{
		{"orders", []string{"customer_id", "total"}},
		{"order_items", []string{"order_id", "product_id"}},
		{"products", []string{"category_id", "price", "stock", "status"}},
		{"customers", []string{"country"}},
		{"categories", []string{"name"}},
	} {
		err := schema.Alter(ctx, indexed.table, func(table *schema.Blueprint) {
			for _, column := range indexed.columns {
				table.Index(column)
			}
		})
		if err != nil {
			return err
		}
	}

	return nil
}

```

Run it and check again. With `--strict`, the command exits with status `1` if anything is left to fix, so you may use it in a script:

```sh
laravel migrate
laravel halogen:doctor --strict
```

## Putting the store on a server

### Building the application

Build the starter's frontend and the binary. If your server runs another system, set `GOOS` and `GOARCH`:

```sh
npm ci
npm run build
go build -o shop .
```

Copy `shop` and the `public/` directory to the server. The panel's own files are inside the binary.

The product photos are uploaded to storage, not built. Keep that directory from one release to the next.

### Setting the environment

Generate a key for the server, once:

```sh
./shop key:generate --show
```

Set it as `APP_KEY`, and use the same key for every release. Anything encrypted with the old key can't be read with another one.

Then set `DATABASE_URL` and these values:

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
QUEUE_CONNECTION=database
```

The Laravel [deployment guide](https://laravel.com/go/docs/0.x/deployment) explains the address and port to listen on, and what to set behind a proxy.

### Starting the store

Create the tables and run the doctor on the server:

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

Then start the application:

```sh
./shop
```

Shipping an order runs in the request itself. Work that you queue, such as an import, needs a second process with the same environment:

```sh
./shop queue:work
```

Let a process manager run both, so that they start again after a crash. Restart both each time you deploy.

:::warning
Never run the seeders or `migrate:fresh` on the server. Create a real account for each person, with a password of their own and the right role.
:::

### Signing in

Open `https://shop.example.com/admin` and sign in as an admin. Look at the dashboard, open an order and check its items. Then sign in as a member of the staff and open `/admin/products/create`. The answer should be `403`.

## Next steps

The store is running. These pages take you further:

- [Deployment](../production/deployment.md) covers backups, storage and monitoring.
- [Global Search](../resources/global-search.md) finds any record from anywhere in the panel.
- [Importing](../resources/importing.md) and [Exporting](../resources/exporting.md) move records in and out.
- [Multi-Factor Authentication](../users/multi-factor-authentication.md) protects the accounts of your team.
