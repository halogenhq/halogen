---
title: Smoke-test every resource
description: Exercise basic resource access and writes for each role, then check panel boot.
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

Add users with denied abilities through the smoke assertion’s denied-user argument. The checks verify refusals as well as successful requests; keep explicit domain assertions for important forbidden changes.

## Read a failure

A smoke failure identifies the resource, user and operation. Check factory validity, policy decisions and the registered page configuration before weakening an assertion.

```text
the `orders` smoke test failed at an update with the edit page's input, which answered 422
```

## Smoke-test what the call can't reach

Add focused requests for nested resources under `under::<OrderResource>(&order.number)` and select other panels with `panel::<P>()`. Test application-specific actions, filters and relationships separately.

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
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
