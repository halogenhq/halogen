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

A request exercises the combined policy, query scope, field and action checks. Shop's staff can list products but cannot edit them. The test checks both the visible create permission and an attempted write, then verifies the stored name.

Give refused writes a `from` URL to inspect their redirect and danger toast. Follow the redirect or carry response cookies into a separate visit. Requests expecting JSON receive the refusal's HTTP status directly. Check stored data as well as the response to prove a denial prevented the write.

## Check what each record allows

`assert_record_allowed` and `assert_record_forbidden` read the list's row abilities for `RecordAbility::View`, `Update` and `Delete`. Check restoration and permanent deletion with `RestoreAction` and `ForceDeleteAction` [assertions](actions.md#check-what-the-page-offers).

Query scopes and `Access::deny_as_not_found` hide records with `404`. A [locked form](../resources/stale-saves.md) refuses a save with `409` and the lock reason; a submission from the edit page presents that reason as a danger toast.

## Check fields and actions per role

For a field protected by `visible_to`, use `assert_form_field_exists` for permitted roles and `assert_form_field_does_not_exist` for excluded roles. For `editable_by`, use `assert_form_field_read_only` when the user can see but cannot edit the field. Attempt a save and check that a forbidden field value is ignored.

Check a denied action with `assert_record_action_hidden` or `assert_record_action_disabled`, then attempt its run through `call_action`. The run must return `403`; the [action guide](actions.md#check-what-the-page-offers) explains the page assertions.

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

`assert_schema_snapshot::<R>(&user, role)` compares the role's resource schema with `tests/snapshots/<slug>.<role>.json` in the host crate. It captures the form and table after visibility rules, excluding relationship-filter options because those are records. The role must serialize to a string, as Shop's `Role` does.

A missing or differing snapshot is written and the assertion fails. Review the diff, then rerun the test. Separate role files make access changes visible in review: an admin-only field belongs only in the admin snapshot.

The comparison redacts values that vary between users or runs:

| Value | Snapshot representation |
|---|---|
| URL starting with `APP_URL` | `{APP_URL}` prefix |
| Date and time | `[timestamp]`; plain dates remain |
| Field default supplied by `default_with` | `[default_with]` |
| Value under a key ending in `token`, `csrf`, `xsrf`, `password`, `secret` or `apikey` | `[redacted]`; matching ignores case, underscores and hyphens |
| URL `signature` parameter | `signature=[redacted]` |

Snapshots evaluate the visible schema without a page request and need no tenant. The resource generator creates one snapshot test named `"user"`; replace that label with tests for your application's roles.

## Check who enters the panel

Exercise the panel's access policy through a dashboard visit such as `page::<ShopDashboard>()`. A refused user receives `403`. Include users denied resource abilities in its [smoke test](smoke-tests.md#check-what-each-role-is-refused).

A guest request ordinarily redirects to login. For panels with [guest access](../users-and-access/guest-access.md), use the [guest access tests](accounts.md#test-what-a-guest-reaches) to check policy-authorized reads.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- Guide: [Authorize a resource](../resources/authorization.md)
- Guide: [Smoke-test every resource](smoke-tests.md)
- Guide: [Field authorization](../forms/field-authorization.md)
