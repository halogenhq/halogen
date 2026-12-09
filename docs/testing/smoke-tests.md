---
title: Smoke-test every resource
description: Exercise each resource through its pages and writes, check denied roles, and test the panel’s boot checks.
type: how-to
related:
  - testing/authorization
  - testing/resources
  - reference/boot-errors
  - production/doctor
prerequisites:
  - testing
---

Check that every resource of your panel works end to end, and refuses each role what its policy denies, with one call per resource.

Before you start: [Set up tests](set-up.md).

## Smoke-test a resource

`assert_resource_smoke::<R>(&app, &user, denied, factory)` exercises the whole resource `R` of the default `Admin` panel, mounted at `/admin` in Shop. `user` must hold every ability under the resource's policy, `denied` lists the users the policy refuses something, and `factory` makes a record of the resource's model:

```rust,no_run,test_harness {title="tests/smoke.rs"}
use app::admin::resources::{OrderResource, ProductResource};
use app::models::{Order, Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_run_the_orders_that_staff_never_delete(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let order = async || Order::factory().create().await;
    assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], order).await
}

#[laravel::test]
async fn admins_keep_the_products_that_staff_read(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let product = async || Product::factory().create().await;
    assert_resource_smoke::<ProductResource>(&app, &admin, [&staff], product).await
}
```

Logged in as `user`, the test makes a record with `factory`, then:

- opens the list on each tab, under each filter, and sorted both ways by each sortable column: a ternary filter at both its values, a select filter at its first option, a relationship filter at its first related record, a date filter at its widest range, and a query filter turned on;
- opens the create page and the record's edit page, or for a [simple resource](../resources/simple-resources.md) such as Shop's categories, its list with the create modal and then the record's edit modal open;
- saves the record with what its edit page's form submits, and expects the edit page, the View page or the list, wherever the resource [sends a save](../resources/create-and-edit-pages.md), or a simple resource's list;
- runs `DeleteAction` on it and expects the list, after which the record's edit page must answer `404`, or, for a resource that [soft-deletes](../resources/soft-deletes.md) its records, the list must leave it out;
- creates a record from the deleted one's values as the create page's form submits them, with every password field filled in and no upload, and expects the created record's page, the list, or a simple resource's list with its create modal open.

Every request's session has passed its user's multi-factor challenge, as after the panel's login. In a panel with [tenants](../panels/tenancy.md), every request goes under `user`'s default tenant, where the panel's login leads them, so `factory` makes its records there, and the test panics when `user` belongs to no tenant.

## Check what each role is refused

Each user in `denied` must be missing one ability at least, whether the resource's policy or the panel's withholds it. For each of them, the test makes a fresh record with `factory`, learns from the policy what that user is refused on it, and checks that the panel refuses exactly that, or everything when the list answers them `403`:

| Denied ability | What the panel must refuse |
|---|---|
| `view_any` | The list, with `403` |
| `create` | The create page and a create |
| `update` | The edit page and a save |
| `delete` | `DeleteAction`, after which the record's edit page still opens for `user` |

Refusing a page means answering `403`, or `404` when `Access::deny_as_not_found` hides the record or the resource's query scope leaves it out. Refusing a write means the same answers, or going back with the panel's error toast, and saving nothing. A denied user who is allowed everything fails the test, so `denied` can't hold a user by mistake.

At Shop, the staff read the catalog, while only an admin changes it, so the products' smoke test above checks that a member of the staff opens the list and gets `403` from the create page, the edit page, a save and a delete. On the orders, the staff do everything but delete.

## Read a failure

When a step fails, the panic names the resource and the step, with the status, the location of a redirect and the opening of the response's body:

```text
the `orders` smoke test failed at an update with the edit page's input, which answered 422
```

A smoke test shows that the resource works at all. What each field, column and action does belongs in tests of their own, beside the resource's: [Test forms](forms.md), [Test tables](tables.md) and [Test actions](actions.md).

## Smoke-test what the call can't reach

The smoke test covers a resource of the default `Admin` panel, mounted at `/admin` in Shop, whose records `factory` makes on their own. Two kinds of resource need tests of their own:

- A [nested resource](../resources/nested-resources.md)'s pages need a parent record, which the smoke test has no way to make. Test its pages through `app.halogen().under::<OrderResource>(&order.number)`, which puts the requests under the parent record (see [Test resource pages and writes](resources.md#test-a-nested-resource)).
- A resource of another panel alone is tested through `app.halogen().panel::<P>()`, with the requests that [Test resource pages and writes](resources.md) shows.

`make:halogen-resource --generate` writes a smoke test that denies nobody. Add the users your policy refuses something as soon as it refuses anyone, one test per resource.

## Check that the panel boots

When the application boots, the panel checks its renderer, resources, pages, clusters, dashboards, tenancy and plugins, and fails once with a report of every problem it found. `assert_panel_boots(&panel)` panics with that same report, so `cargo test` finds the mistake before a deploy does:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

`halogen:install` writes this file. Inside a `#[laravel::test]`, the check reads the application's configuration as the boot does, so a plugin's config section that isn't set fails, and so do the logo, asset modules and theme that the public directory doesn't hold. Outside an application, it runs every check that the code alone decides. An application with [several panels](../panels/multiple-panels.md) calls it once for each.

The report lists each problem on a line of its own, with how to fix it:

```text
the panel at `/admin` can't boot:
- OrderResource and ArchivedOrderResource share the slug `orders`, so only the first would be reachable: give each its own
```

Every check and its message is in [Boot checks and errors](../reference/boot-errors.md).

## Compare the resources with the database

The boot check reads no database. [`halogen:doctor`](../production/doctor.md) compares each resource with its model's table, and reports the indexes that its sorts and searches need. Run it in a test, and the test fails on any problem the doctor reports in any of the application's panels:

```rust,no_run,test_harness {title="tests/doctor.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_doctor_finds_nothing(app: Application) {
    app.command("halogen:doctor --strict")
        .await
        .assert_successful();
}
```

## See also

- Guide: [Test authorization](authorization.md)
- Reference: [Boot checks and errors](../reference/boot-errors.md)
- Reference: [`halogen::testing`](reference.md#checks-of-a-whole-resource-or-panel)
- Guide: [Check a release with the doctor](../production/doctor.md)
