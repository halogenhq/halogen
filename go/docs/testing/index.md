# Testing

Set up a test database, open a page as each role and check your whole panel with a few lines.

## Introduction

You may test a panel like any other part of your Laravel application. Send a request as a user, then check the response and the database. Halogen adds helpers for the parts of a panel, such as tables, forms and actions.

This test creates two orders and opens the **Pending** tab as a staff member. The tab should list only one of them:

```go title="tests/orders_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffSeeOnlyPendingOrdersInThePendingTab(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order, func(o *models.Order) {
		o.Number, o.Status = "87001", models.OrderStatusPending
	})
	shipped := client.Create(factories.Order, func(o *models.Order) {
		o.Number, o.Status = "87002", models.OrderStatusShipped
	})

	page := client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=8700").AssertOK()
	halogentest.ReadList(t, page).
		AssertTableColumnExists("number").
		AssertCountTableRecords(1).
		AssertCanSeeTableRecords(pending.Number).
		AssertCanNotSeeTableRecords(shipped.Number)
}

```

Check which order is in the list, and not only how many there are. A test that only counts also passes when the list shows the wrong order.

## Setting up the tests

Write a function that gives each test a client of your application. This one runs your migrations and your seeder in a database that no other test uses:

```go title="tests/tests.go"
import (
	"os"
	"testing"

	"go.laravel.com/laraveltest"

	"shop/bootstrap"
)

// New returns a client of Shop, seeded.
func New(t testing.TB, with ...laraveltest.Option) *laraveltest.Client {
	env := map[string]string{"APP_ENV": "testing"}
	if os.Getenv("DATABASE_URL") == "" {
		env["DATABASE_URL"] = "sqlite::memory:"
	}
	with = append([]laraveltest.Option{
		laraveltest.Env(env),
		laraveltest.RefreshDatabase,
		laraveltest.SeedOnce("database"),
	}, with...)

	return laraveltest.New(t, bootstrap.Options(), with...)
}

```

Shop's tests use SQLite in memory by default. If you set `DATABASE_URL` to PostgreSQL or MySQL, each test gets its own copy of that database. The database user must be allowed to create databases. All tests of a package must name the same seeder.

### Adding the helpers

The helpers are in the package `halogenhq.dev/halogen/halogentest`. They check that each answer has the shape that the browser expects: the pages, their messages and errors, and the JSON of the HTTP API. Read a list with `ReadList`, a form with `ReadFormPage` and any other page with `ReadPage`:

```go title="tests/orders_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheTeamOpensTheOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))

	orders := client.ActingAs(&staff).Get("/admin/orders").
		AssertOK().
		AssertProp("resource.slug", "orders")
	halogentest.ReadList(t, orders).AssertTableColumnExists("number")
}

```

Check the status of a response before you read its page. If your application has a `resources/js/pages` directory, Laravel's own `AssertInertia` fails on a page of the panel, because it looks for the page's file there.

Every helper is in the [reference of `halogentest`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest).

### Running the tests

Run your tests with `go test ./...`. To run a single test, name it with `-run`, as in `go test ./tests -run TestOrders`.

## Testing as each role

Open the same page as two roles, and check what each of them gets. In Shop, everyone may read the customers, but only an admin may delete one:

```go title="tests/customers_test.go"
import (
	"net/url"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffKeepTheCustomersThatAdminsDelete(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	// The seed's customers come first, so the search finds this one.
	found := "/admin/customers?search=" + url.QueryEscape(customer.Name)

	list := client.ActingAs(&staff).Get(found).AssertOK()
	halogentest.ReadList(t, list).
		AssertCanSeeTableRecords(customer.ID).
		AssertRecordForbidden(schema.RecordAbilityDelete, customer.ID)

	list = client.ActingAs(&admin).Get(found).AssertOK()
	halogentest.ReadList(t, list).AssertRecordAllowed(schema.RecordAbilityDelete, customer.ID)
}

```

Without `ActingAs`, the request comes from a guest.

### Testing another panel

The address names the panel, as in `/warehouse/orders`. If the panel has tenants, the address also names the store, as in `/admin/north/orders`. The user must belong to that store.

## Checking the whole panel

### Starting the panel

Halogen checks your panel when your application starts. It finds mistakes such as two resources with the same address, or a filter on a column that doesn't exist. The installer writes this test for you:

```go title="tests/panel_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
}

```

If you have several panels, check each of them.

You may check a single resource with `AssertResourceBoots`. To read its fields and columns as a user sees them, call `ResourceSchema` with that user's context, as in `client.ActingAs(&staff).Context()`. Without a user, it returns every field.

### Trying every page of a resource

You may try a whole resource with one helper. It sorts and filters the list, opens each tab, and opens the Create and Edit pages. Then it saves a record, deletes it and creates it again through the form:

```go title="tests/smoke_test.go"
import (
	"context"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAdminsRunTheOrdersThatStaffNeverDelete(t *testing.T) {
	client := tests.New(t)
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	order := func(ctx context.Context) (*models.Order, error) {
		order, err := factories.Order.Create(ctx)
		return &order, err
	}
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Orders(), &manager, order, &staff)
}

func TestAdminsKeepTheProductsThatStaffRead(t *testing.T) {
	client := tests.New(t)
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product := func(ctx context.Context) (*models.Product, error) {
		product, err := factories.Product.Create(ctx)
		return &product, err
	}
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Products(), &manager, product, &staff)
}

```

Give the helper these users and this function:

- A user who may do everything with the resource.
- The users who may not. The helper checks that each of them is refused at least one thing.
- A function that creates a record. The helper calls it more than once, so a value that must be unique, such as an email address, has to differ each time.

The helper doesn't run your own actions, so test those yourself. If your resource [leaves out a page](../resources/index.md#leaving-out-pages), it skips that page. Without an Edit page, it doesn't create a record through the form either, because it reads the values from that page. It opens the View page only when there is no Edit page.

If a save answers `422`, your function makes a record that your own form doesn't accept. Compare its values with the form's rules.

For a [nested resource](../resources/nested-resources.md), use `AssertNestedResourceSmoke`, which also takes the key of the parent. Your function must then create records of that parent.

### Comparing the panel with the database

Your panel may need a column or an index that your migrations don't create. The [health checks](../production/health-checks.md) find this. You may run them in a test:

```go title="tests/doctor_test.go"
import (
	"testing"

	"shop/tests"
)

func TestTheDoctorFindsNothing(t *testing.T) {
	tests.New(t).Command("halogen:doctor --strict").AssertSuccessful()
}

```

## Testing in a browser

The tests above don't open a browser. To test the keyboard, the layout or a component of your own, you may use [Playwright](https://playwright.dev). Install it with a package that checks accessibility:

```sh
npm install --save-dev @playwright/test @axe-core/playwright
npx playwright install chromium
```

Create a database that only these tests use, and put its address in `E2E_DATABASE_URL`.

:::warning
The `migrate:fresh` command below deletes every table of that database. Check its name before you run the command.
:::

Build your application, fill the database and start the server:

```sh
go build -o shop-e2e .
export DATABASE_URL="${E2E_DATABASE_URL:?}"
./shop-e2e migrate:fresh --seed --force
./shop-e2e serve --port 8001
```

Set `baseURL` to `http://127.0.0.1:8001` in Playwright's configuration, then run the tests in another terminal:

```sh
npx playwright test --trace retain-on-failure
```

You may start from Shop's [test of an order](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/orders.spec.ts). It ships an order from the list, finds it under **Shipped** and checks the accessibility of the page.

### Starting the server from Playwright

Playwright may also start the server for you. Copy Shop's [configuration](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/playwright.config.ts), then build the application and fill the database as above. Leave out the command that starts the server. 

Pass the port and the database in two variables:

```sh
E2E_PORT=8001 E2E_DATABASE_URL="${E2E_DATABASE_URL:?}" npx playwright test
```

### Writing reliable browser tests

Follow these rules to get the same result on each run:

- Look for a message inside the region named **Notifications**. The page also announces it to screen readers, so its text is there twice.
- If several runs work at the same time, give each its own database and port.
- Compare screenshots only from the same browser with the same fonts.
- Write tests for the keyboard, because the accessibility check doesn't cover it.
- If a test fails, open its trace with `npx playwright show-trace` to see each request.

## What to test next

- [Resources](resources.md): lists, forms, permissions, exports, pages and widgets.
- [Actions and accounts](actions-and-accounts.md): actions, events, logins and tenants.
- [Plugins and APIs](plugins-and-apis.md): plugins, the MCP server, the HTTP API and the assistant.

## Available methods

| Option | Method | Does |
|---|---|---|
| Start a request | `client.ActingAs` | Begin a request to the panel. |
| Another panel | The address | Choose the panel. |
| Tenant | The address | Choose the store. |
| Read a page | `ReadPage`, `ReadList`, `ReadFormPage` | Check the page's shape and read it. |

| Panel | `AssertPanelBoots` | Check that the panel starts. |
| Resource | `AssertResourceBoots`, `ResourceSchema` | Check one resource, or read its schema. |
| Whole resource | `AssertResourceSmoke` | List, create, edit and delete a record. |
| Nested resource | `AssertNestedResourceSmoke` | Do the same under a parent. |
