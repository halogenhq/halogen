---
title: Test authorization
description: Check each role’s access, verify denied writes change nothing and snapshot each role’s resource schema.
type: how-to
related:
  - core-concepts/authorization
  - resources/authorization
  - testing/smoke-tests
  - testing/accounts
prerequisites:
  - core-concepts/authorization
---

Check each role's page access, available controls and stored writes through the panel's routes.

Before you start: [Set up tests](set-up.md) with a user factory state for every role.

## Log in as each role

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

A request runs the policy, the query scope, and the field and action checks together. Shop's staff can list products but can't edit them, so the test checks the create permission that the list shows, then attempts a write and reads the stored name back.

Give a refused write a `from` URL to inspect its redirect and danger toast, then follow the redirect or carry the response's cookies into a separate visit. A request that expects JSON receives the refusal's HTTP status directly. Check the stored data as well as the response: only the data proves that the denial prevented the write.

## Check what each record allows

`assert_record_allowed` and `assert_record_forbidden` read the list's row abilities for `RecordAbility::View`, `Update` and `Delete`. Check restoration and permanent deletion with the `RestoreAction` and `ForceDeleteAction` [assertions](actions.md#check-what-the-page-offers).

Query scopes and `Access::deny_as_not_found` hide records with `404`. A [locked form](../resources/stale-saves.md) refuses a save with `409` and the lock's reason, which a submission from the edit page shows as a danger toast.

## Check fields and actions per role

For a field that `visible_for` protects, use `assert_form_field_exists` for the roles it admits and `assert_form_field_does_not_exist` for the others. For `editable_for`, use `assert_form_field_read_only` when the user can see the field but not edit it. Then attempt a save and check that the forbidden field's value is ignored.

Check a denied action with `assert_record_action_hidden` or `assert_record_action_disabled`, then attempt to run it through `call_action`. The run must return `403`; the [action guide](actions.md#check-what-the-page-offers) explains the page assertions.

## Keep each role's view in a snapshot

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

`assert_schema_snapshot::<R>(&user, role)` compares the role's resource schema with `tests/snapshots/<slug>.<role>.json` in the host crate. It captures the form and the table after their visibility rules, without the relationship filters' options, which are records. The role must serialize to a string, as Shop's `Role` does.

A missing or different snapshot is written and the assertion fails, so review the diff and rerun the test. One file per role puts an access change in plain sight in review: a field that only admins see belongs in the admin's snapshot alone.

The comparison redacts the values that vary between users or runs:

| Value | In the snapshot |
|---|---|
| A URL that starts with `APP_URL` | The `{APP_URL}` prefix |
| A date and time | `[timestamp]`; a plain date stays |
| A field's default that `default_with` computes | `[default_with]` |
| A value under a key that ends in `token`, `csrf`, `xsrf`, `password`, `secret` or `apikey` | `[redacted]`; the match ignores case, underscores and hyphens |
| A URL's `signature` parameter | `signature=[redacted]` |

A snapshot evaluates the visible schema without a page request and needs no tenant. The resource generator writes one snapshot test, labelled `"user"`; replace it with a test for each of your application's roles.

## Check who enters the panel

Exercise the panel's access policy through a dashboard visit, such as `page::<ShopDashboard>()`. A refused user receives `403`. Include the users that a resource's abilities deny in its [smoke test](smoke-tests.md#check-what-each-role-is-refused).

A guest's request redirects to the login page. For a panel with [guest access](../users-and-access/guest-access.md), the [guest access tests](accounts.md#test-what-a-guest-reaches) check the reads that the policy allows a guest.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- Guide: [Authorize a resource](../resources/authorization.md)
- Guide: [Smoke-test every resource](smoke-tests.md)
- Guide: [Field authorization](../forms/field-authorization.md)
