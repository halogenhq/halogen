---
title: Smoke-test every resource
description: Exercise basic resource access and writes for each role, nested resources under a parent record included, then check panel boot.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Run a resource smoke assertion for every role with different access. Complete [test setup](set-up.md) and provide valid factories first.

## Smoke-test a resource

`assert_resource_smoke::<R>(&app, &allowed, denied, factory).await?` walks the resource as its allowed user. It passes MFA and uses the default tenant where applicable. The allowed user must have every resource ability; denied users must lack at least one. The factory creates valid records for the write cycle.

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

## Check what each role is refused

Add users with denied abilities through the smoke assertion's denied-user argument. The checks verify refusals as well as successful requests; keep explicit domain assertions for important forbidden changes.

## Read a failure

A smoke failure identifies the resource, user and operation. Check factory validity, policy decisions and the registered page configuration before weakening an assertion.

```text
the `orders` smoke test failed at an update with the edit page's input, which answered 422
```

## Smoke-test a nested resource [#smoke-test-what-the-call-cant-reach]

A [nested resource's](../resources/nested-resources.md) pages live under a parent record, so its smoke test names that record's route key: `assert_nested_resource_smoke::<OrderItemResource>(&app, &admin, &order.number, [&staff], item).await?` walks the list, pages and writes under `/admin/orders/{order}/order-items`. Its factory creates records of that parent, as `async || OrderItem::factory().for_(OrderItem::order, &order).create().await` does, since a record of another parent is a `404` there. `assert_resource_smoke` on a nested resource panics with the nested form to call.

Select other panels with `panel::<P>()`, and test application-specific actions, filters and relationships with focused requests.

## Check that the panel boots

`assert_panel_boots(&panel)` runs declaration checks without HTTP. Inside an application it also reads configured assets, disks and plugin sections. Call it for each panel. A failure reports all discovered configuration problems together.

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

```text
the panel at `/admin` can't boot:
- OrderResource and ArchivedOrderResource share the slug `orders`, so only the first would be reachable: give each its own
```

## Compare the resources with the database

Boot checks do not inspect tables. Run `halogen:doctor --strict` after migrations to check table presence, form-bound nullability and selected index paths. Strict mode fails on findings.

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

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Nest a resource under its parent](../resources/nested-resources.md)
- Testing: [Test resource pages and writes](resources.md)
- Reference: [Testing helpers and assertions](reference.md)
