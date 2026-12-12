---
title: Test resource pages and writes
description: Visit resource pages and verify writes, validation, conflicts, relationships and nested records.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Send requests through the registered resource and verify their effects in storage. Complete [test setup](set-up.md) first.

## Open a page

Use `index`, `create`, `edit` and `show` for List, Create, Edit and View. Record helpers take route keys: order numbers, product slugs or customer IDs in Shop. Keep a panel value for repeated requests and clone it before consuming query builders. URL helpers provide `from` and redirect targets.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_team_finds_an_order_by_its_number(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263" }).await?;
    let other = create!(Order::factory() { number: "20417" }).await?;
    let panel = app.halogen();

    panel
        .clone()
        .search("10263")
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<OrderResource>()
        .assert_table_column_exists(Order::number)
        .assert_count_table_records(1)
        .assert_can_see_table_records([&order.number])
        .assert_can_not_see_table_records([&other.number]);

    panel
        .edit::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_form_field_exists("number")
        .equals("record.status", OrderStatus::Pending);
    Ok(())
}
```

## Assert on a page

`assert_halogen()` understands bundled page components and returns `AssertableHalogenPage`. With `contract-checks`, props are validated against the neutral JSON Schema contract. Core’s TypeScript types are generated from that contract; Rust’s types are checked against it.

Select `resource::<R>()` before typed column assertions. Use names for fields, filters and related entries. Combine Halogen assertions with `equals`, `has`, `has_count` and `missing`; fetch deferred props with `reload_only`.

## Read a failure

Failure reports include status, error or toast, component, URL and the expectation. Large shared translation, panel and head props are omitted. Missing-component assertions list available names. Follow redirects before asserting on a destination page.

```text
403 Forbidden: Only an admin changes the catalog.
`Halogen/Error` at /admin/products/aria-headphones/edit

expected the Halogen page `Halogen/Resources/Edit`, but it's `Halogen/Error`

props, without translations, panel, head:
{
  "auth": { … },
  "error": { "message": "Only an admin changes the catalog.", "status": 403 },
  …
}
```

## Create, save and delete a record

`store` and `update` take model-typed `FormData`; deletion runs through `DeleteAction`. Read storage after each write. Updates preserve omitted values; creates use form defaults and reject missing required input. Use raw helpers for malformed JSON.

Ordinary saves redirect to Edit, with configured redirects or policy access choosing another destination. `_another` requests another create; `_section` saves a section. `autosave` suppresses the success toast.

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_adds_renames_and_deletes_a_customer(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let panel = app.halogen();

    panel
        .store::<CustomerResource>(
            FormData::new()
                .set(Customer::name, "Mai Pham")
                .set(Customer::email, "mai@example.com")
                .set(Customer::country, "Vietnam"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let mai = Customer::query()
        .filter(Customer::email.eq("mai@example.com"))
        .first()
        .await?
        .expect("Mai is a customer");

    panel
        .update::<CustomerResource>(
            mai.id,
            FormData::new().set(Customer::name, "Mai Pham Thi"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(&panel.edit_url::<CustomerResource>(mai.id));

    panel
        .call_action::<CustomerResource, DeleteAction>(mai.id, ())
        .acting_as(&admin)
        .await
        .assert_redirect_to(&panel.index_url::<CustomerResource>());
    Ok(())
}
```

## Save from a simple resource's modal

The same create and edit helpers open the simple resource’s List page with `create=1` or `edit=<key>`. Inspect `modal` after opening it, save through the ordinary helper and follow the list redirect. Check validation while the modal remains open.

```rust,no_run,test_harness {title="tests/categories.rs"}
use app::admin::resources::CategoryResource;
use app::models::{Category, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_renames_a_category_in_the_lists_modal(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let audio = create!(Category::factory() { name: "Audio", slug: "audio" }).await?;
    let panel = app.halogen();
    assert_eq!(
        panel.edit_url::<CategoryResource>(audio.id),
        format!("/admin/categories?edit={}", audio.id)
    );

    panel
        .edit::<CategoryResource>(audio.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("recordModal.record.name", "Audio");

    panel
        .update::<CategoryResource>(
            audio.id,
            FormData::new()
                .set(Category::name, "Sound")
                .set(Category::slug, "sound"),
        )
        .acting_as(&admin)
        .from(&panel.index_url::<CategoryResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Category saved");
    Ok(())
}
```

## Check validation errors

For JSON writes, use `assert_halogen_invalid(&["field"])` to validate the error response against the contract. For redirected form writes, carry cookies into the destination visit and check its error bag. Send valid values for unrelated required fields so the test isolates its intended rule.

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_customer_needs_an_email_address(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let panel = app.halogen();
    let nameless = || {
        FormData::new()
            .set(Customer::name, "Mai Pham")
            .set(Customer::email, "")
    };

    panel
        .store::<CustomerResource>(nameless())
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    let rejected = panel
        .store::<CustomerResource>(nameless())
        .acting_as(&staff)
        .submitted_from(&panel.create_url::<CustomerResource>())
        .await;
    rejected.assert_redirect_back_with_errors(&["email"]);

    panel
        .create::<CustomerResource>()
        .acting_as(&staff)
        .with_cookies_from(&rejected)
        .await
        .assert_halogen()
        .resource::<CustomerResource>()
        .assert_has_form_errors([Customer::email])
        .assert_not_notified();
    Ok(())
}
```

## Assert on the save's toast

Follow the save’s redirect or carry its cookies into a visit, then call `assert_notified(Status::Success, title)`. Notifications are flashed as the `toasts` array. Check the stored record alongside the message.

## Catch a stale save

Read the Edit page’s `record.version`, change the record through another write, then submit the earlier version. Assert the conflict and verify that the stale request overwrote nothing. Version checks also apply to autosaves and versioned actions.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_save_over_a_newer_order_writes_nothing(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { shipping_country: "Vietnam" }).await?;
    let panel = app.halogen();

    let opened = panel
        .edit::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .prop("record.version")
        .cloned()
        .expect("the order's version");
    order.clone().update().shipping_country("Japan").await?;

    let mine = FormData::new()
        .set(Order::shipping_country, "Thailand")
        .version(opened);
    panel
        .update::<OrderResource>(&order.number, mine)
        .acting_as(&staff)
        .from(&panel.edit_url::<OrderResource>(&order.number))
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.shipping_country", "Japan");
    Ok(())
}
```

## Test the View page

Use `show::<R>(key)`, inspect `Halogen/Resources/View` and assert infolist entries or the read-only form. `assert_infolist_entry_hidden` passes for an entry that the page hides on View and for one that it leaves out of the schema, as it leaves out an entry, or a layout's entries, that `visible_for` hides from the user; when the page shows the entry, the failure lists the entries it shows. Check related values and lazy entries separately, including denied access and records outside the scope.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::action::EditAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_view_page_reads_the_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263", notes: None }).await?;

    app.halogen()
        .show::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .component("Halogen/Resources/View")
        .assert_infolist_entry_state("number", "10263")
        .assert_infolist_entry_exists("shipped_at")
        .assert_header_action_visible::<EditAction>();
    Ok(())
}
```

## Test the trash

Soft-deleted records disappear from ordinary lists. Apply the trash filter and exercise `RestoreAction` and `ForceDeleteAction` under permitted and denied roles. Verify storage as well as the resulting page.

## Test a relation manager

Select the owner record with `relation_manager::<R, M>(key)` and send the manager’s list, form or action requests. Its related resource’s scope and policy apply. Exercise forged keys from another owner and check that writes cannot cross the relationship.

## Test a nested resource

Use `under::<OrderResource>(&order.number)` before the helpers of a [nested resource](../resources/nested-resources.md). Every request then goes under the order: the pages and writes, the record and bulk actions, `update_column`, the exports and `export_rows`, the saved views and the uploads, and `resource::<R>()` on a page accepts the bound slug, as `orders/10263/order-items`. Test a child under another parent's key, which answers `404`, as well as a valid child. A page's `subNavigationBadges` loads after it, so read the parent's sub-navigation badge with `reload_only(&["subNavigationBadges"])`.

## Open a create page with values

Build typed create URLs inside the panel’s `scope` so panel and tenant context resolve. Visit the resulting URL and inspect the initial form values. URL input is still subject to normal authorization and save validation.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_order_taken_from_a_customer_starts_with_them(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;

    let url = app
        .halogen::<User>()
        .scope(async || {
            OrderResource::create_url_with(|data| {
                data.set(Order::customer_id, customer.id)
            })
        })
        .await?;
    let page = app.get(&url).acting_as(&staff).await.assert_halogen();
    assert_eq!(page.form_field("customer_id")["default"], customer.id);
    Ok(())
}
```

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
