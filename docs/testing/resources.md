---
title: Test resource pages and writes
description: Open resource pages, create and save records, check validation and stale saves, and test nested resources and relation managers.
type: how-to
related:
  - testing/forms
  - testing/tables
  - testing/authorization
  - testing/reference
prerequisites:
  - testing
  - core-concepts/writes
---

Test a resource's pages and stored data with requests typed by its resource and model.

Before you start: [Set up tests](set-up.md).

## Open a page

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

`index`, `create`, `edit` and `show` open the list, create, edit and View pages. `TestPanel` builds their URLs from the registered resource. Record helpers take route keys: Shop's orders use their numbers and its customers use their IDs.

Keep a panel value to send several requests. Query builders such as `search` consume that value, so clone it before building a separate query. [Table tests](tables.md) cover searches, sorts and filters.

Use `index_url`, `create_url`, `show_url` and `edit_url` for redirect assertions and the request's `from` URL.

## Assert on a page

`assert_halogen()` returns an `AssertableHalogenPage`. Its `component` assertion supports pages embedded in the renderer bundle; the framework's `assert_inertia().component` expects a page file in the host application.

For Halogen page components, it also checks props against `halogen::schema::props`, including unexpected keys. These Rust types generate the renderer's TypeScript types, so a changed server prop fails page tests as well as frontend type checks.

Call `resource::<OrderResource>()` to check the resource and type subsequent column assertions. Fields, filters and infolist entries use names because they can represent [extra inputs](../forms/extra-inputs.md) or related values such as `customer__name`.

Mix Halogen assertions with `equals`, `has`, `has_count` and `missing`. Read a field's schema with `form_field(name)`, or request deferred props with `reload_only(&["…"])`. The [assertion reference](reference.md#assertions-on-a-page) lists the available checks.

## Read a failure

An assertion failure shows the response status and error or toast message, the component and URL, the failed expectation, and the page props:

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

The report omits the shared `translations`, `panel` and `head` props. Missing-field, column, entry, action and widget assertions list what the page contains. A redirect contains no page: use `follow_redirects()` before asserting on the destination.

## Create, save and delete a record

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

`store` creates a record; `update` saves one. Both accept `FormData` typed by the model's columns. Run a deletion through the built-in `DeleteAction`.

A create and an update ordinarily lead to the edit page. [Redirect configuration](../resources/create-and-edit-pages.md) can select another destination; users unable to update land on the View page if allowed, otherwise the list. A deletion sent from a list URL returns to it with its query intact.

`FormData::set` accepts the field's writable type: booleans, decimals, text, plaintext for a password hash, and a value or `None` for optional columns. On update, omitted fields keep their values. On create, form defaults fill omissions; required fields without values fail validation. Use `store_raw` or `update_raw` with JSON to test malformed input that the typed builder rejects.

Set special submission modes before the helper: `query([("_another", 1)])` for **Create & create another**, or `query([("_section", 1)])` for a [section's save](../forms/section-and-fieldset.md). `autosave::<R>(key, input)` sends an [autosave](../forms/drafts-and-autosave.md) without a success toast.

## Save from a simple resource's modal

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

A [simple resource](../resources/simple-resources.md) opens create and edit forms over its list. Its URL helpers return `?create=1` and `?edit={key}`; the edit modal's values and version live in `recordModal.record`. Successful saves return to the list. A separate `/admin/categories/{key}/edit` route does not exist and returns `404`.

## Check validation errors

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

JSON submissions return `422` with field errors, checked by `assert_invalid`. Call `submitted_from(page)` after setting the body to submit as an Inertia form instead. Validation then redirects to the form with an error bag. Carry the response cookies into the next visit to inspect it with `assert_has_form_errors`.

Text [normalization](../forms/transforming-values.md) runs before validation, so whitespace alone fails `required`. Missing or out-of-scope relationship records fail on the relationship field. After a successful save, `assert_has_no_form_errors()` checks the destination page.

## Assert on the save's toast

Follow a write's redirect, or visit its destination with `with_cookies_from(&response)`, to read flashed notifications in their sent order. Creates and updates use titles such as "Customer created" and "Customer saved", include the record title in the body, and offer **View** when permitted. A deletion reports "Deleted.".

`assert_notified(status, title)` matches a toast by status and title. `assert_notification(notification)` compares the complete `halogen::Notification`, including body, icon and actions; panel links are absolute URLs. `assert_not_notified()` checks that no toast was sent, including a validation failure.

## Catch a stale save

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

Send `record.version` back through `FormData::version` to test [stale-save protection](../resources/stale-saves.md). If the record has changed, the save writes nothing and flashes its current values under `conflict.theirs`. A simple resource uses `recordModal.record.version` and returns to its list. Section saves and autosaves have the same conflict behavior without a toast.

## Test the View page

Shop's orders have an infolist with `number` and `shipped_at`, as described in [View pages](../resources/view-page.md):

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

Infolist assertions use the entry's column name, related name such as `customer__name`, or explicit state name. `assert_infolist_entry_hidden` checks operation-based hiding of an entry or its layout. Fetch lazy entries with `reload_only(&["lazyEntries.<section>"])` before asserting on their state.

## Test the trash

On a [soft-deleting resource](../resources/soft-deletes.md), run `DeleteAction` and check that the default list omits the record. Its pages remain available for restoration.

With `TrashedFilter::new()`, `filter_named("trashed", true)` includes active and deleted records; `false` includes only deleted records. Check the rows by route key. Then run `RestoreAction` and verify the record returns to the default list, or `ForceDeleteAction` and verify its edit page returns `404`. Exercise both permitted and denied roles.

## Test a relation manager

Select a manager with `relation_manager::<R, M>(key)`, using the owner's route key. Shop's items use `relation_manager::<OrderResource, ItemsRelationManager>(&order.number)`.

The returned `TestRelationManager` provides:

- `page()` and `prop()` for the owner's edit tab or the manager's [relation page](../resources/relation-managers.md) and its table prop;
- `search`, `sort`, `filter` and `query` for table state under the relation's name, using the related model's columns;
- `store`, `edit`, `update` and `view` for related-record modals, with the related model's `FormData`;
- `call_action` and `call_bulk_action` for row and toolbar actions;
- `link::<A>(keys)`, `linkable::<A>(search)` and `options(field, search)` for attaching, associating and relationship choices.

View requests authorize against the owner's View page; the other requests use its edit access. Records outside the manager and managers hidden by `is_visible` return `404`.

## Test a nested resource

Call `under::<Parent>(key)` before a [nested resource's](../resources/nested-resources.md) helpers. Requests then address records under that parent. A child belonging to another parent returns `404` from its pages and actions; a save sent from the list redirects there with a danger toast and writes nothing.

## Open a create page with values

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

Build [`create_url_with`](../resources/linking.md) inside `scope` so the URL uses the selected panel and tenant. Name the user model with `app.halogen::<User>()` when no resource request can infer it. The resulting create page carries starting values in each field's `default`, and relationship labels in `optionLabels`.

## See also

- Guide: [Test forms](forms.md)
- Guide: [Test authorization](authorization.md)
- Reference: [`halogen::testing`](reference.md)
- Concept: [The life of a write](../core-concepts/writes.md)
