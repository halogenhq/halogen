---
title: Test authorization
description: Check that each role reaches what its policies allow, that denied writes change nothing, and keep each role's view in a snapshot.
type: how-to
related:
  - core-concepts/authorization
  - resources/authorization
  - testing/smoke-tests
  - testing/accounts
prerequisites:
  - core-concepts/authorization
---

Test what each role of your panel may see and change, end to end, through the requests that a browser would send.

Before you start: [Set up tests](set-up.md), with a factory state for each role.

## Log in as each role

Test authorization through the panel's routes, as a user of each role, rather than by calling a policy: a request reaches every check the panel makes, the policy's, the query scope's, the field's and the action's. Shop's staff read the catalog, while only an admin changes it, so a member of the staff opens a product's list and nothing that writes:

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

The panel sends a refused write back to the page it came from with the policy's message as a danger toast, rather than to an error page, so the request needs its `from`. Follow the redirect to read the toast, or send a second request with `with_cookies_from(&denied)` to assert on both the redirect and the toast. A request that expects JSON gets the `403` itself. Always check the record afterwards too: a refusal is the absence of a write.

## Check what each record allows

For each row, the list tells the table which abilities the policy grants on it, and `assert_record_allowed(RecordAbility::Update, key)` and `assert_record_forbidden(RecordAbility::Delete, key)` read them, for `View`, `Update` and `Delete`. A restore and a permanent delete aren't among them: assert those through `RestoreAction` and `ForceDeleteAction` on the record, with the [action assertions](actions.md#check-what-the-page-offers).

When the resource's query scope leaves a record out, every page and write of it answers `404` rather than `403`, and so does a record that `Access::deny_as_not_found` hides, so a user learns nothing of a record they may not see. A [locked form](../resources/stale-saves.md) refuses a save with `409` and the lock's reason, which a request `from` the edit page reads as a danger toast.

## Check fields and actions per role

A field that `visible_to` keeps from a role isn't on that role's pages at all, and a field that `editable_by` keeps from them is read-only:

- `assert_form_field_does_not_exist("unit_cost")` passes for the role that may not see a field, and `assert_form_field_exists` for the role that may;
- `assert_form_field_read_only("price")` passes for the role that sees the field and may not change it;
- the save of a field a user may not change ignores its value, so check the stored record after the save.

An action that a role may not run is hidden or disabled on its rows, which `assert_record_action_hidden` and `assert_record_action_disabled` check, and its run answers `403`, which `call_action` checks: see [Test actions](actions.md#check-what-the-page-offers).

## Keep each role's view in a snapshot

`assert_schema_snapshot::<R>(&user, role)` holds what a role sees of a resource against a file of your crate, `tests/snapshots/<slug>.<role>.json`, such as `tests/snapshots/orders.admin.json`. The role's view is the schema that the resource's pages send the user, the form and the list's table, without every field, column and action that `visible_to` withholds:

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

When the file is missing or differs, the assertion writes it and fails, naming it, so you review the diff and commit it. A field that only admins see changes `orders.admin.json` alone, and a field a role loses shows in that role's file, so a change that widens what a role sees shows in review. With one test per role, one run refreshes every stale file.

`role` names the file: anything that serializes as a string, such as your `Role` enum. The snapshot reads the resource's schema without a request, so it needs no tenant, and the options of a relationship filter, which are records, stay out of it. Before the comparison, the snapshot is redacted, so it reads the same on every machine:

| In the schema | In the snapshot |
|---|---|
| A URL that starts with the application's `APP_URL` | `{APP_URL}`, as `{APP_URL}/admin/orders` |
| A date and time, such as a default of the current time | `[timestamp]`; a plain date stays |
| The default that a field's `default_with` gives the user who opens the page | `[default_with]` |
| The value under a key that names a CSRF token, a password, a secret or an API key: a key ending in `token`, `csrf`, `xsrf`, `password`, `secret` or `apikey`, in any case, with or without `_` and `-` | `[redacted]` |
| The `signature` parameter of a URL | `signature=[redacted]` |

`make:halogen-resource --generate` writes a snapshot test for one role, `"user"`: turn it into one test per role of your application.

## Check who enters the panel

The panel's own policy, as `Panel::new(AdminPolicy::view_panel)`, decides who enters at all. A user it refuses gets `403` from every page, which a test checks on the dashboard, `app.halogen().page::<ShopDashboard>()`. The users a resource's policy refuses something belong in its [smoke test](smoke-tests.md#check-what-each-role-is-refused), which checks every page and write against the policy in one call.

A request without `acting_as` is a guest's, which the panel sends to its login page. A panel with [guest access](../users-and-access/guest-access.md) lets guests read what the policies open to them, which [Test account flows](accounts.md#test-what-a-guest-reaches) covers.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- Guide: [Authorize a resource](../resources/authorization.md)
- Guide: [Smoke-test every resource](smoke-tests.md)
- Guide: [Field authorization](../forms/field-authorization.md)
