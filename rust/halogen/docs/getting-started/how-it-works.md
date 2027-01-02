# How It Works

Follow a page from its address to the browser, and a save from the form to the database.

## Introduction

Your Rust code describes each page: its fields, its columns and who may see them. Your application sends that description to the browser with the values, and a renderer draws it.

This page follows one order from the moment someone opens it until they save it. You can build a panel without knowing this. Read it when you wonder where a rule belongs.

## Opening a page

Sam opens `/admin/orders/10263/edit`. Halogen asks these questions in order, and each one can end the request:

1. **Is someone signed in?** A guest goes to the login page, and comes back to this address after signing in.
2. **May they use the panel?** The rule you gave the [panel](../users/index.md) decides. If it says no, the answer is `403`.
3. **Is anything still missing?** A panel may ask for a verified email, a [second factor](../users/multi-factor-authentication.md) or the password once more.
4. **Which tenant is this?** Only a panel with [tenants](../users/tenancy.md) asks. If Sam doesn't belong to the tenant, the answer is `404`.
5. **Can this order be found?** Halogen looks for it with the resource's `query`. If the query leaves the order out, the answer is `404`.
6. **May they edit it?** Halogen asks the [policy](../users/policies.md) about this one order. If it says no, the answer is `403`. A policy that hides the order with `Access::deny_as_not_found` makes it a `404`.

Then Halogen sends the form, the order's values and the actions that Sam may run. The menu lists only the resources whose `view_any` lets him in.

The first page arrives as HTML. After that, [Inertia](https://inertiajs.com) asks for data only. Every one of these requests goes through the same checks.

### Adding your own middleware

A panel has its own middleware for sessions, cookies and CSRF protection. It doesn't use the middleware of your website, so a change to one doesn't affect the other.

To run something on every panel request, use `middleware`. To run it once the panel has let the user in, use `auth_middleware`. This happens before the email and second factor are checked. If your panel lets guests read some pages, it runs for them too. [Panels](../panels/index.md) shows both.

## Drawing the page

Here is a small form with a text field and a select:

```rs title="src/admin/resources/products.rs" preview="A form with an SKU field and an open Category select, where Headphones is chosen."
use halogen::form::{Form, Select, TextInput};

use crate::models::{Category, Product};

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sku)
            .label("SKU")
            .required()
            .max_length(32),
        Select::relationship(Product::category_id, Category::name)
            .label("Category")
            .searchable()
            .required(),
    ))
}
```

Halogen turns this into a **schema**, a description in JSON. It says that there is a text field with a limit of 32 characters, and a select with a search box.

The **renderer** draws the schema. There is one for React, one for Vue and one for Svelte, and you [choose it](installation.md#choosing-a-renderer) when you install Halogen. Your binary contains its files, so your server needs no Node. If you want to read the schema, see its [reference](../shared/schema.md).

When the built-in fields aren't enough, you may add [your own component](../customization/custom-components.md). You may also change the [colors](../customization/themes.md) or the [words](../panels/languages.md). The panel comes in English and Vietnamese.

## Finding mistakes early

A field belongs to a column, a resource to a policy and a link to a page. Halogen checks these connections as early as it can.

### When you compile

A field knows the type of its column. In this form, the SKU is text, the stock is a number and the featured flag is a switch:

```rs title="src/admin/resources/products.rs" preview="A form with an SKU, a stock number with a units suffix and a Featured switch that is on."
use halogen::form::{Form, TextInput, Toggle};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sku).required().max_length(32),
        TextInput::new(Product::stock).min_value(0).suffix("units"),
        Toggle::new(Product::featured),
    ))
}
```

If you put a switch on the product's name by mistake, the code doesn't compile:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components([Toggle::new(Product::name)])
}
```

The message says why:

```text
error[E0277]: a boolean component can't show a column of type `String`
```

The same goes for the name of a hook. This one should be `before_save`:

```rust,compile_fail title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }

    async fn before_safe(_order: &Order, _input: &(), _user: &User) -> laravel::Result<()> {
        Ok(())
    }
}
```

The compiler stops here too:

```text
error[E0407]: method `before_safe` is not a member of trait `halogen::ResourceHooks`
```

### When the application starts

Some mistakes only show when the whole panel is put together, such as two resources with the same address. Halogen looks for these when the application starts. It also checks that a create form can't leave one of its required fields empty, and that every link between resources leads somewhere.

If it finds a problem, the application doesn't start, and the message says [what to change](../reference/error-messages.md). A test runs the same check, so you find out before you deploy:

```rs title="tests/admin/panel_boots.rs"
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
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

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    /// An order that left the warehouse stays on the books: cancel it instead.
    async fn before_delete(order: &Order, _user: &User) -> laravel::Result<()> {
        if !order.status.is_open() {
            return Err(laravel::abort_with(
                409,
                format!("Order #{} has shipped. Cancel it instead.", order.number),
            ));
        }
        Ok(())
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

The sample shows a short form. To use the hook, copy only `before_delete` into your own resource.

There are hooks for creating, saving and deleting, and you may replace the write itself. [Lifecycle Hooks](../resources/lifecycle-hooks.md) explains them all.

### Reacting to a write

Use an [event](../reference/events.md) for work that belongs to another part of your application. Halogen sends one when a record is created, updated or deleted, and when an action runs. This listener puts the items of a cancelled order back in stock:

```rs title="src/listeners.rs"
use halogen::events::RecordUpdated;
use laravel::event::{Event, listener};

use crate::models::{OrderItem, Product};

/// Puts a cancelled order's items back on the shelf, with the save that cancels it.
#[listener(at_dispatch)]
pub async fn restock_cancelled_order(
    event: Event<RecordUpdated>,
) -> laravel::Result<()> {
    let cancelled = event
        .change("status")
        .is_some_and(|status| status.new == "cancelled");
    let Some(order_id) = event
        .key
        .as_i64()
        .filter(|_| event.resource == "orders" && cancelled)
    else {
        return Ok(());
    };
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .get()
        .await?;
    for item in items {
        if let Some(mut product) = Product::find(item.product_id).await? {
            product.increment(Product::stock, item.quantity).await?;
        }
    }
    Ok(())
}
```

If the save runs in a transaction, a listener with `at_dispatch` runs inside it. If the listener fails, the order isn't cancelled either. Without a transaction, the order is already saved, and the failure is only reported.

A listener without `at_dispatch` waits until the save is complete, which is what you want for an email.

### Using a transaction

A transaction makes several writes succeed or fail together. Halogen opens one when it needs to, such as when it checks a version, saves the rows of a repeater or stores a file.

To wrap every write in your panel, hooks included, use the panel's `database_transactions` method. A single resource may opt out with `database_transactions = false`. A write that needs a transaction, such as one that checks a version, still gets one.
