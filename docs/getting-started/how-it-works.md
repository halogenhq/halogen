---
title: How It Works
description: Follow a page from its address to the browser, and a save from the form to the database.
type: explanation
related:
  - panels/index
  - resources/index
  - resources/lifecycle-hooks
  - users/authorization
  - shared/schema
---

## Introduction

A Halogen panel has two halves. Your :rust[Rust]:go[Go]:php[PHP] code describes each page: its fields, its columns and who may see them. A renderer in the browser draws what the code describes. Your application sends the description and the values, and you write no frontend code.

This page follows one order through both halves. First someone opens it, then they save it. You don't need any of this to build a panel, but it helps when you wonder where a rule belongs.

## Opening a page [#request-lifecycle]

Say that Sam opens `/admin/orders/10263/edit`. These steps run in order, and each one can end the request:

:::rust
1. **Is someone signed in?** A guest goes to the login page, and comes back to this address after signing in.
2. **May they use the panel?** The rule you gave the [panel](../users/index.md) decides. If it says no, the answer is `403`.
3. **Is anything still missing?** A panel may ask for a verified email, a [second factor](../users/multi-factor-authentication.md) or the password once more.
4. **Which tenant is this?** Only a panel with [tenants](../users/tenancy.md) asks. If Sam doesn't belong to the tenant, the answer is `404`.
5. **Can this order be found?** Halogen looks the order up within the resource's `query`. If the query excludes the order, the answer is `404`.
6. **May they edit it?** The [policy](../users/policies.md) is asked about this one order. If it says no, the answer is `403`, or `404` if the policy uses `Access::deny_as_not_found` to hide the order.
:::

:::go
1. **Is someone signed in?** A guest goes to the login page, and comes back to this address after signing in.
2. **May they use the panel?** The rule you gave the [panel](../users/index.md) decides. If it says no, the answer is `403`.
3. **Is anything still missing?** A panel may ask for a verified email, a [second factor](../users/multi-factor-authentication.md) or the password once more.
4. **Which tenant is this?** Only a panel with [tenants](../users/tenancy.md) asks. If Sam doesn't belong to the tenant, the answer is `404`.
5. **Can this order be found?** Halogen looks the order up within the resource's `QueryFunc`. If the query excludes the order, the answer is `404`.
6. **May they edit it?** The [policy](../users/policies.md) is asked about this one order. If it says no, the answer is `403`, or `404` if the policy uses `auth.DenyAsNotFound` to hide the order.
:::

:::php
1. **Is someone signed in?** A guest goes to the login page, and comes back to this address after signing in.
2. **May they use the panel?** The rule you gave the [panel](../users/index.md) decides. If it says no, the answer is `403`.
3. **Which tenant is this?** Only a panel with [tenants](../users/tenancy.md) asks. If Sam doesn't belong to the tenant, the answer is `404`.
4. **Can this order be found?** Halogen looks the order up within the resource's `query`. If the query excludes the order, the answer is `404`.
5. **May they edit it?** The [policy](../users/policies.md) is asked about this one order. If it says no, the answer is `403`, or `404` if the policy answers with `Response::denyAsNotFound` to hide the order.
:::

Then Halogen builds the page. It sends the form, the order's values and the actions that Sam may run. The menu lists only the resources whose :rust[`view_any`]:go[`ViewAny`]:php[`viewAny`] lets him in.

The first page arrives as HTML. After that, [Inertia](https://inertiajs.com) asks for data only, so moving between pages is fast. :rust[Some requests ask for even less: when a dashboard widget refreshes, the rest of the page isn't loaded again.]:go[Some requests ask for even less: when a dashboard widget refreshes, the rest of the page isn't loaded again.] Every request goes through the same checks.

### Adding your own middleware

A panel has its own middleware for sessions, cookies and CSRF protection. It doesn't use the middleware of your website, so a change to one doesn't affect the other.

To run something on every panel request, use :rust[`middleware`]:go[`Middleware`]:php[`middleware`]. To run it once the panel has let the user in, use :rust[`auth_middleware`]:go[`AuthMiddleware`]:php[`authMiddleware`]. This happens before the email and second factor are checked. If your panel lets guests read some pages, it runs for them too. [Panels](../panels/index.md) shows both.

## Drawing the page [#schema-and-renderers]

Here is a small form with a text field and a select:

::include[../../rust/examples/shop/docs/getting-started/src/how_it_works.rs#getting-started/how-it-works/schema-and-renderers-1]{meta='title="src/admin/resources/products.rs" preview="A form with an SKU field and an open Category select, where Headphones is chosen."'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/schema-and-renderers/admin/products.go#getting-started/how-it-works/schema-and-renderers-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/how-it-works.php#getting-started/how-it-works/schema-and-renderers-1]{meta='title="app/Admin/ProductResource.php"'}

Halogen turns this into a **schema**: a JSON description that says there is a text field with a limit of 32 characters, and a select with a search box. The values travel separately, so the browser can keep the schema and load only the next record.

The **renderer** draws the schema. There is one for React, one for Vue and one for Svelte, and you [choose it](installation.md#choosing-a-renderer) when you install Halogen. :rust[Your binary contains its files]:go[Your binary contains its files]:php[The package contains its files], so your server needs no Node. The schema is the same for every language that Halogen supports, and the [reference](../shared/schema.md) describes it.

:::rust
When the built-in fields aren't enough, you may add [your own component](../customization/custom-components.md). You may also change the [colors](../customization/themes.md) or the [words](../panels/languages.md). The panel comes in English and Vietnamese.
:::

:::go
When the built-in fields aren't enough, you may add [your own component](../customization/custom-components.md). You may also change the [colors](../customization/themes.md) or the [words](../panels/languages.md). The panel comes in English and Vietnamese.
:::

:::php
The panel comes in English and Vietnamese.
:::

## Finding mistakes early [#type-safety]

A panel has many small connections: a field to its column, a resource to its policy, a link to its page. Halogen checks them as early as it can.

### When you :rust[compile]:go[compile]:php[write the code] [#when-you-compile]

A field knows the type of its column. In this form, the SKU is text, the stock is a number and the featured flag is a switch:

::include[../../rust/examples/shop/docs/getting-started/src/how_it_works.rs#getting-started/how-it-works/type-safety-1]{meta='title="src/admin/resources/products.rs" preview="A form with an SKU, a stock number with a units suffix and a Featured switch that is on."'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/type-safety/admin/products.go#getting-started/how-it-works/type-safety-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/how-it-works.php#getting-started/how-it-works/type-safety-1]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Suppose you put a switch on the product's name by mistake:
:::

::include[../../rust/examples/shop/tests/compile_fail/getting_started/how_it_works/compiler_catches.rs#getting-started/how-it-works/type-safety-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

:::rust
The code doesn't compile, and the message says why:

```text
error[E0277]: a boolean component can't show a column of type `String`
```

The same goes for the name of a hook. This one should be `before_save`:
:::

::include[../../rust/examples/shop/tests/compile_fail/getting_started/how_it_works/compiler_catches_2.rs#getting-started/how-it-works/type-safety-5]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

:::rust
The compiler stops here too, and suggests the right name:

```text
error[E0407]: method `before_safe` is not a member of trait `halogen::ResourceHooks`
```
:::

:::go
If you put the switch on the product's name by mistake, as in `form.NewToggle(&p.Name)`, the code doesn't compile. A toggle takes a pointer to a `bool`.

A text input accepts both text and numbers, so the compiler can't check all of its methods. If you set `MinValue` on a name, for example, Halogen finds it when the application starts. It also finds a pointer to a field of another model, or of a value that Halogen didn't pass to your function.
:::

:::php
Your editor and [PHPStan](https://phpstan.org) know the columns of your model, so they point out `$product->skuu` before you run anything. With Larastan installed, `halogen:install` sets this up.

PHP itself doesn't check the type of a column. If you put a toggle on the product's name, the [test of your panel](#when-the-application-starts) finds it.
:::

### When the :rust[application starts]:go[application starts]:php[panel starts] [#when-the-application-starts]

Some mistakes only show when the whole panel is put together, such as two resources with the same address. :rust[Halogen looks for these at boot.]:go[Halogen looks for these at boot.]:php[Halogen looks for these when the panel starts.] :rust[It also checks that a create form can't leave one of its required fields empty, and that every link between resources leads somewhere.]:go[It also checks that a create form can't leave one of its required fields empty, and that every link between resources leads somewhere.]:php[It also checks that every link between resources leads somewhere.]

:rust[If it finds a problem, the application doesn't start, and the message says what to change. [Error Messages](../reference/error-messages.rust.md) lists them. A test runs the same check, so you find out before you deploy:]:go[If it finds a problem, the application doesn't start, and the message says what to change. [Error Messages](../reference/error-messages.rust.md) lists them. A test runs the same check, so you find out before you deploy:]:php[While `APP_DEBUG` is on, a panel with a problem shows an error that says what to change. In production, the check is off. The test that the installer writes runs it, so you find out before you deploy:]

::include[../../rust/examples/shop/tests/panel_boots.rs#getting-started/how-it-works/type-safety-8]{meta='title="tests/panel_boots.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/type-safety/tests/panel_test.go#getting-started/how-it-works/type-safety-8]{meta='title="tests/panel_test.go"'}

::include[../../php/examples/shop/tests/Samples/PanelBootsTest.php#getting-started/how-it-works/type-safety-8]{meta='title="tests/Feature/AdminPanelTest.php"'}

:::rust
The boot check doesn't look at your database. For that, run the [doctor](../production/health-checks.md), which compares each resource with its table.
:::

:::go
The boot check doesn't look at your database. For that, run the [doctor](../production/health-checks.md), which compares each resource with its table.
:::

:::php
The test also compares each resource with its table and its policy. It finds a required column that the create form may leave empty, for example.
:::

### When a request arrives

The rest depends on who is asking and what they send. A list only accepts the filters, tabs, sorts and page sizes that you declared, whatever the address says. If you hide a page from the menu, remember that its address still exists. The policy is what protects it, so [test](../testing/resources.md) each role.

## Saving a record [#writes]

Sam changes the order and saves. The form is sent to `PATCH /admin/orders/10263`, and all the checks above run again. Then:

1. **The version is checked.** If someone else saved the order in the meantime, Sam sees a [conflict](../resources/editing-records.md) and nothing is overwritten. :rust[A resource may turn this check off.]:go[A resource may turn this check off.]
2. **The fields are checked.** Halogen ignores any field that Sam may not change, and validates the others. If something is wrong, the form shows the error and nothing is saved.
3. **Your hooks run and the order is saved.** One hook runs before the write and may stop it. Another runs after it.
4. **An event is sent.** Other parts of your application may react to it.

If Sam's session ended while he was typing, the form asks him to sign in and keeps what he wrote. If only the page's security token expired, he sees a message and saves again.

### Stopping a write

A hook runs at one moment of the write. This one refuses to delete an order unless it is pending or processing. :rust[The answer is `409`, with the message for the user:]:go[The answer is `409`, with the message for the user:]:php[The user stays on the page and sees the message:]

::include[../../rust/examples/shop/docs/getting-started/src/how_it_works.rs#getting-started/how-it-works/writes-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/writes/admin/orders.go#getting-started/how-it-works/writes-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/HowItWorks/OrderResource.php#getting-started/how-it-works/writes-1]{meta='title="app/Admin/OrderResource.php"'}

The sample shows a short form. To use the hook, copy only :rust[`before_delete`]:go[the `BeforeDelete` call]:php[`beforeDelete`] into your own resource.

:rust[There are hooks for creating, saving and deleting, and you may replace the write itself.]:go[There are hooks for creating, saving and deleting, and you may replace the write itself.]:php[There are hooks for creating, saving and deleting.] [Lifecycle Hooks](../resources/lifecycle-hooks.md) explains them all.

### Reacting to a write

An [event](../reference/events.md) suits work that belongs to another part of your application. Halogen sends one when a record is created, updated or deleted, and when an action runs. When an order is cancelled, for example, this listener puts its items back on the shelf:

::include[../../rust/examples/shop/docs/getting-started/tests/samples/how_it_works.rs#getting-started/how-it-works/writes-2]{meta='title="src/listeners.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/writes/listeners/restock_cancelled_order.go#getting-started/how-it-works/writes-2]{meta='title="listeners/restock_cancelled_order.go"'}

::include[../../php/examples/shop/docs/app/HowItWorks/RestockCancelledOrder.php#getting-started/how-it-works/writes-2]{meta='title="app/Listeners/RestockCancelledOrder.php"'}

:::rust
If the save runs in a transaction, a listener with `at_dispatch` runs inside it. If the listener fails, the order isn't cancelled either. Without a transaction, the order is already saved, and the failure is only reported.

A listener without `at_dispatch` waits until the save is complete, which is what you want for an email.
:::

:::go
Register it with `laravel.ListenAtDispatch`. If the save runs in a transaction, the listener runs inside it, and if it fails, the order isn't cancelled either. Without a transaction, the order is already saved, and the failure is only reported.

Any other listener waits until the save is complete, which is what you want for an email.
:::

:::php
Laravel finds the listener in `app/Listeners` by the type of its `handle` method. It runs once the save is complete, which is also what you want for an email. If it fails, the order stays cancelled. For work that must succeed or fail with the save, use a hook.
:::

### Using a transaction

:::rust
A transaction makes several writes succeed or fail together. Halogen opens one when it needs to, such as when it checks a version, saves the rows of a repeater or stores a file.

To wrap every write in your panel, hooks included, use the panel's `database_transactions` method. A single resource may opt out with `database_transactions = false`. A write that needs a transaction, such as one that checks a version, still gets one.
:::

:::go
A transaction makes several writes succeed or fail together. Halogen opens one when it needs to, such as when it checks a version, saves the rows of a repeater or stores a file.

To wrap every write in your panel, hooks included, use the panel's `DatabaseTransactions` method. A single resource may opt out with `WithoutDatabaseTransactions`. A write that needs a transaction, such as one that checks a version, still gets one.
:::

:::php
A transaction makes several writes succeed or fail together. Halogen runs every write of a record in one, with its hooks. If a hook throws an exception, nothing is saved.
:::
