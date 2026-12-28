# How It Works

Follow a page from its address to the browser, and a save from the form to the database.

## Introduction

Your Go code describes each page: its fields, its columns and who may see them. Your application sends that description to the browser with the values, and a renderer draws it.

This page follows one order from the moment someone opens it until they save it. You can build a panel without knowing this. Read it when you wonder where a rule belongs.

## Opening a page

Sam opens `/admin/orders/10263/edit`. Halogen asks these questions in order, and each one can end the request:

1. **Is someone signed in?** A guest goes to the login page, and comes back to this address after signing in.
2. **May they use the panel?** The rule you gave the [panel](../users/index.md) decides. If it says no, the answer is `403`.
3. **Is anything still missing?** A panel may ask for a verified email, a [second factor](../users/multi-factor-authentication.md) or the password once more.
4. **Which tenant is this?** Only a panel with [tenants](../users/tenancy.md) asks. If Sam doesn't belong to the tenant, the answer is `404`.
5. **Can this order be found?** Halogen looks for it with the resource's `Scope` and `QueryFunc`. If the query leaves the order out, the answer is `404`.
6. **May they edit it?** Halogen asks the [policy](../users/policies.md) about this one order. If it says no, the answer is `403`. A policy that hides the order with `auth.DenyAsNotFound` makes it a `404`.

Then Halogen sends the form, the order's values and the actions that Sam may run. The menu lists only the resources whose `ViewAny` lets him in.

The first page arrives as HTML. After that, [Inertia](https://inertiajs.com) asks for data only. Every one of these requests goes through the same checks.

### Adding your own middleware

A panel has its own middleware for sessions, cookies and CSRF protection. It doesn't use the middleware of your website, so a change to one doesn't affect the other.

To run something on every panel request, use `Middleware`. To run it once the panel has let the user in, use `AuthMiddleware`. This happens before the email and second factor are checked. If your panel lets guests read some pages, it runs for them too. [Panels](../panels/index.md) shows both.

## Drawing the page

Here is a small form with a text field and a select:

```go title="admin/products.go" preview="A form with an SKU field and an open Category select, where Headphones is chosen."
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ProductForm binds a product's SKU and its category.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32),
		form.NewSelect(&p.CategoryID).
			Relationship(&p.Category, &p.Category.Name).
			Label("Category").
			Searchable().
			Required(),
	)
}

```

Halogen turns this into a **schema**, a description in JSON. It says that there is a text field with a limit of 32 characters, and a select with a search box.

The **renderer** draws the schema. There is one for React, one for Vue and one for Svelte, and you [choose it](installation.md#choosing-a-renderer) when you install Halogen. Your binary contains its files, so your server needs no Node. If you want to read the schema, see its [reference](../shared/schema.md).

When the built-in fields aren't enough, you may add [your own component](../customization/custom-components.md). You may also change the [colors](../customization/themes.md) or the [words](../panels/languages.md). The panel comes in English and Vietnamese.

## Finding mistakes early

A field belongs to a column, a resource to a policy and a link to a page. Halogen checks these connections as early as it can.

### When you compile

A field knows the type of its column. In this form, the SKU is text, the stock is a number and the featured flag is a switch:

```go title="admin/products.go" preview="A form with an SKU, a stock number with a units suffix and a Featured switch that is on."
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ProductForm is the products' form: the SKU as text of 32 characters at
// most, the stock as a number of units from 0, and the featured flag as a
// switch.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).Required().MaxLength(32),
		form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
		form.NewToggle(&p.Featured),
	)
}

```

If you put the switch on the product's name by mistake, as in `form.NewToggle(&p.Name)`, the code doesn't compile. A toggle takes a pointer to a `bool`.

A text input accepts both text and numbers, so the compiler can't check all of its methods. If you set `MinValue` on a name, for example, Halogen finds it when the application starts. It also finds a pointer to a field of another model, or of a value that Halogen didn't pass to your function.

### When the application starts

Some mistakes only show when the whole panel is put together, such as two resources with the same address. Halogen looks for these when the application starts. It also checks that a create form can't leave one of its required fields empty, and that every link between resources leads somewhere.

If it finds a problem, the application doesn't start, and the message says what to change. [Error Messages](.md) lists them. A test runs the same check, so you find out before you deploy:

```go title="tests/panel_test.go"
import (
	"testing"

	"shop/tests"
)

// TestThePanelBoots builds Shop as its tests do, which fails the test with
// every problem that the panel's Register finds.
func TestThePanelBoots(t *testing.T) {
	tests.New(t)
}

```

The boot check doesn't look at your database. For that, run the [doctor](../production/health-checks.md), which compares each resource with its table.

### When a request arrives

The rest depends on who is asking and what they send. A list only accepts the filters, tabs, sorts and page sizes that you declared, whatever the address says. If you hide a page from the menu, remember that its address still exists. The policy is what protects it, so [test](../testing/resources.md) each role.

## Saving a record

Sam changes the order and saves. The form is sent to `PATCH /admin/orders/10263`, and all the checks above run again. Then:

1. **The version is checked.** If someone else saved the order in the meantime, Sam sees a [conflict](../resources/editing-records.md) and nothing is overwritten. A resource may [turn this check off](../resources/editing-records.md#allowing-one-save-to-overwrite-another).
2. **The fields are checked.** Halogen ignores any field that Sam may not change, and validates the others. If something is wrong, the form shows the error and nothing is saved.
3. **Your hooks run and the order is saved.** One hook runs before the write and may stop it. Another runs after it.
4. **An event is sent.** Other parts of your application may react to it.

If Sam's session ended while he was typing, the form asks him to sign in and keeps what he wrote. If only the page's security token expired, he sees a message and saves again.

### Stopping a write

This hook refuses to delete an order unless it is pending or processing. The answer is `409`, with the message for the user:

```go title="admin/orders.go"
import (
	"context"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders keeps an order that left the warehouse on the books: the user
// cancels it instead.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		BeforeDelete(func(_ context.Context, order *models.Order) error {
			if !order.Status.IsOpen() {
				return web.Errorf(http.StatusConflict, "Order #%s has shipped. Cancel it instead.", order.Number)
			}
			return nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

The sample shows a short form. To use the hook, copy only the `BeforeDelete` call into your own resource.

There are hooks for creating, saving and deleting, and you may replace the write itself. [Lifecycle Hooks](../resources/lifecycle-hooks.md) explains them all.

### Reacting to a write

Use an [event](../reference/events.md) for work that belongs to another part of your application. Halogen sends one when a record is created, updated or deleted, and when an action runs. This listener puts the items of a cancelled order back in stock:

```go title="listeners/restock_cancelled_order.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

// RestockCancelledOrder puts a cancelled order's items back on the shelf,
// with the save that cancels it. List it with
// laravel.ListenAtDispatch(listeners.RestockCancelledOrder), so that it runs
// in the save's transaction. The event's Key is the order's ID.
func RestockCancelledOrder(ctx context.Context, e halogen.RecordUpdated) error {
	status, changed := e.Change("status")
	if e.Resource != "orders" || !changed || string(status.New) != `"cancelled"` {
		return nil
	}
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", e.Key).Get(ctx)
	if err != nil {
		return err
	}
	for _, item := range items {
		restocked := model.Query[models.Product]().WhereEq("id", item.ProductID)
		if _, err := restocked.Increment(ctx, "stock", int64(item.Quantity)); err != nil {
			return err
		}
	}

	return nil
}

```

Register it with `laravel.ListenAtDispatch`. If the save runs in a transaction, the listener runs inside it, and if it fails, the order isn't cancelled either. Without a transaction, the order is already saved, and the failure is only reported.

Any other listener waits until the save is complete, which is what you want for an email.

### Using a transaction

A transaction makes several writes succeed or fail together. Halogen opens one when it needs to, such as when it checks a version, saves the rows of a repeater or stores a file.

To wrap every write in your panel, hooks included, use the panel's `DatabaseTransactions` method. A single resource may opt out with `WithoutDatabaseTransactions`. A write that needs a transaction, such as one that checks a version, still gets one.
