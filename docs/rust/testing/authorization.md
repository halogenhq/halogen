---
title: Test authorization
description: Prove each role sees the permitted schema and cannot change forbidden records.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Exercise policy decisions through HTTP and read stored values after denied writes. Create a user for each role in [test setup](set-up.md).

## Log in as each role

The request combines panel access, resource policy, query scope and field authorization. Check the page’s offered controls, attempt the forbidden operation and reload the record from storage.

For redirect-based denials, supply `from`, follow the response and inspect the danger toast. JSON requests receive the refusal’s status. A response assertion alone does not prove storage stayed unchanged.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_read_the_catalog_and_change_nothing(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let product = Product::factory().create().await?;
    let panel = app.halogen();
    let products = panel.index_url::<ProductResource>();

    panel
        .index::<ProductResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&product.slug])
        .equals("canCreate", false);
    panel
        .edit::<ProductResource>(&product.slug)
        .acting_as(&staff)
        .await
        .assert_forbidden();

    let renamed = FormData::new().set(Product::name, "Renamed");
    panel
        .update::<ProductResource>(&product.slug, renamed)
        .acting_as(&staff)
        .from(&products)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Only an admin changes the catalog.");
    assert_eq!(Product::find_or_fail(product.id).await?.name, product.name);
    Ok(())
}
```

## Check what each record allows

Check `RecordAbility::View`, `Update` and `Delete` with `assert_record_allowed` and `assert_record_forbidden`. Use action assertions for restore and force-delete controls. Scoped-out records and `Access::deny_as_not_found` return `404`. Locked saves return `409` with the lock reason.

## Check fields and actions per role

Use presence assertions for `visible_for`, and read-only assertions for `editable_for`. Submit forbidden field values and check they are ignored. Test hidden or disabled actions by calling them directly too: refusal must return `403`.

## Keep each role's view in a snapshot

`assert_schema_snapshot::<R>(&user, role)` compares visible form and table schemas with `tests/snapshots/<slug>.<role>.json`. The role serializes as a string. Relationship option records are excluded. A changed or absent file is written and the test fails; review the diff and rerun.

Snapshots redact secrets, signatures, timestamps, computed defaults and the application URL. They evaluate schema without a page request or tenant. Replace the generator’s generic user snapshot with your real roles.

```rust,no_run,test_harness {title="tests/schema_snapshots.rs"}
use app::admin::resources::OrderResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_orders(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    assert_schema_snapshot::<OrderResource>(&admin, Role::Admin).await
}

#[laravel::test]
async fn staff_see_the_orders(_app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    assert_schema_snapshot::<OrderResource>(&staff, Role::Staff).await
}
```

## Check who enters the panel

Visit a dashboard as admitted and refused users. Refused authenticated users receive `403`; ordinary guests redirect to login. For guest-access panels, test the permitted reads without authentication and verify all writes remain unavailable.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
