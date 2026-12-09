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

Test what a resource's pages show each user and what its writes store, with requests typed by the resource and its model's columns.

Before you start: [Set up tests](set-up.md).

## Open a page

`app.halogen()` returns a `TestPanel`, whose helpers build each page's URL from the resource's slug and return the framework's `TestRequest`. `index`, `create`, `edit` and `show` open the list, the create page, the edit page and the View page, and `assert_halogen()` opens the page to Halogen's assertions:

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

A record goes by its route key, the key in its URLs: Shop's orders go by their number, as `/admin/orders/10263/edit`, and its customers by their id. A `TestPanel` is a value, so `let panel = app.halogen();` keeps one whose helpers each send a request of their own. The helpers that set the query string, such as `search`, take the panel by value, so clone a kept one first.

`index_url`, `create_url`, `show_url` and `edit_url` return the pages' URLs, for the framework's `from` and for `assert_redirect_to`. The helpers that set the list's search, sorts and filters before `index` are on [Test tables](tables.md).

## Assert on a page

`assert_halogen()` gives back an `AssertableHalogenPage`. Prefer it to the framework's `assert_inertia()`, whose `component` looks for a page file in your `resources/js/pages`: Halogen's pages come in the renderer's bundle.

On one of Halogen's own pages, the props are checked on the way: `halogen::schema::props` has a type for each page, as `ResourcesIndexProps` for `Halogen/Resources/Index`, which the renderer's TypeScript types are generated from, and the props must deserialize as it with no keys but its own. Rename a prop on the server and every test that reads the page fails, as the renderer's type check does.

`resource::<OrderResource>()` checks the page's resource and types the chain from there, so the assertions that name a column take the model's own, such as `assert_table_column_exists(Order::number)`, and a column of another model doesn't compile. Fields, filters and entries are named in text, since a field can be an [extra input](../forms/extra-inputs.md) with no column and an entry a relation's column, as `customer__name`.

Each assertion hands the page back, so they chain, mixed with the framework's `equals`, `has`, `has_count` and `missing` on the props, as `equals("record.status", ..)` on an edit page. `form_field(name)` returns a field's props, as `form_field("number")["maxLength"]`, and `reload_only(&["…"])` asks again for the props it names, as a lazy section or a modal does. Every assertion is listed in [the reference](reference.md#assertions-on-a-page).

## Read a failure

The panic of a failed assertion opens with the response and ends with the expectation. The first line holds the status and the message of an error page, or the title of the first toast. Then come the component and the URL, the expectation, and the props, without the `translations`, `panel` and `head` that every page carries:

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

An assertion that can't find a column, field, entry, action or widget names the ones it found, as "expected the page to show the widget `shop-overview`, but it shows […]". A redirect holds no page, so `assert_halogen()` panics on one with its status and where it leads; send the request with `follow_redirects()` to reach the page at the end.

## Create, save and delete a record

`store` and `update` send what the create and edit pages' forms send, with the input as a `FormData` of the model's columns. A delete runs the built-in `DeleteAction` through `call_action`:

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

A create redirects to the record's edit page, and a save back to it, unless the resource or the panel [sends them elsewhere](../resources/create-and-edit-pages.md). A user who may not update the record they saved lands on its View page when they may view it, and on the list when they may not. A delete sent `from` the list, as `.from("/admin/customers?page=2")`, goes back to that list with its search, filters and page.

`FormData::set` takes a value of the type the field writes: a `bool` for a `bool` column, a `Decimal` for a price, text for a `String` and for the plaintext behind a `PasswordHash`, and for an `Option` column a value or `None`, which empties it. A field left out keeps its value on an update. On a create, the server fills its form default; a required field without a value or a default fails validation. `.set(Customer::name, 42)` and a column of another model don't compile; to send what a form never would, such as a value the column rejects, use `store_raw` and `update_raw`, which take any JSON.

The form's other buttons add to the query string, which `query` sets ahead of the helper: **Create & create another** is `store` under `query([("_another", 1)])`, and a [section with its own save](../forms/section-and-fieldset.md) is `update` under `query([("_section", 1)])`. `autosave::<R>(key, input)` is the save that an [autosaving](../forms/drafts-and-autosave.md) edit page makes unprompted, which returns without a toast.

## Save from a simple resource's modal

A [simple resource](../resources/simple-resources.md), such as Shop's categories, creates and edits its records in a modal over its list. `create_url` and `edit_url` give the list with the modal open, `/admin/categories?create=1` and `/admin/categories?edit={key}`, and `create` and `edit` visit it. The list then carries the modal's record under `recordModal.record`, with its version, and a save goes back to the list with its toast:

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

The record has no create or edit page, so `/admin/categories/{key}/edit` answers `404`.

## Check validation errors

Sent as JSON, invalid input gets `422` with the errors, which the framework's `assert_invalid` reads. The panel's forms submit through Inertia instead, which turns a validation error into a redirect back to the form with an error bag. `submitted_from(page)` sends the request that way, and the errors then show on the page the redirect leads to, where `assert_has_form_errors` names them by column:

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

Before validating, the server [trims and strips](../forms/transforming-values.md) each text value, so a name of spaces fails `required`. After a write that succeeds, `assert_has_no_form_errors()` checks that the page it leads to shows no error. A relationship value that names no record, or one the user's query scope leaves out, is a validation error on its field.

## Assert on the save's toast

A write flashes its notifications, and the page it redirects to shows them as toasts, in the order they were sent. A create or a save names the model, as "Customer created" or "Customer saved", with the record's title in the body and a **View** action when the user may view the record. A delete reports "Deleted.".

`assert_notified(status, title)` passes when a toast has that status and title. `assert_notification(notification)` compares one toast in full, written as a `halogen::Notification` with its status, title, body, icon and actions; a link in it to a page of the panel is absolute, as `laravel::url::to` makes it. `assert_not_notified()` passes when the page shows no toast, as after a form that came back with errors. Follow the redirect to read the toast, or send a second request with `with_cookies_from(&first)` to assert on both the redirect and the toast.

## Catch a stale save

The edit page carries the record's [version](../resources/stale-saves.md) in `record.version`, and `FormData::version` sends it back with the save. When the record changed since that version, the save writes nothing and returns with a `conflict` flash that holds the record's current values:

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

A simple resource's modal sends the version that `recordModal.record.version` holds and goes back to the list with the same flash. A section's save and an autosave run into the same conflict without a toast.

## Test the View page

`show` opens a record's [View page](../resources/view-page.md), whose infolist the entry assertions read. Add an infolist to `OrderResource` as [View pages](../resources/view-page.md) describes, including entries for `number` and `shipped_at`, before running this test:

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

Name an entry after its column, as `number`, after its relation's column, as `customer__name`, or by the name its `state` gives it. `assert_infolist_entry_hidden` passes when `hidden_on` or `visible_on` removes the entry or its layout on the page. Entries in a lazy section arrive in a request of their own: `reload_only(&["lazyEntries.<section>"])` fetches them, and `assert_infolist_entry_state` tells you so rather than reading them.

## Test the trash

For a resource with [soft deletes](../resources/soft-deletes.md), run `DeleteAction` and check that the default list omits the record. Its pages remain reachable for a restore.

With `TrashedFilter::new()` on the table, `filter_named("trashed", true)` lists deleted and active records together. `filter_named("trashed", false)` lists only deleted records. Check both lists by route key with `assert_can_see_table_records` and `assert_can_not_see_table_records`.

Run `RestoreAction` through `call_action` and check that the record returns to the default list. Run `ForceDeleteAction` on another deleted record and check that its edit page answers `404`. Test both actions as each role: the policy’s `restore` and `force_delete` decide whether they are offered and whether their requests run.

## Test a relation manager

`relation_manager::<R, M>(key)` gives a `TestRelationManager` for the manager `M` under the record of `R` whose route key is `key`, typed by the manager's related model. For Shop's order items, `app.halogen().relation_manager::<OrderResource, ItemsRelationManager>(&order.number)` reaches the items under one order:

- `page()` opens the page that shows the manager, the owner's edit page with the manager's tab, or the manager's own [relation page](../resources/relation-managers.md) when the owner lists one, and `prop()` names the prop that holds its table;
- `search`, `sort`, `filter` and `query` set the manager's table state under the relation's name, as `items[search]`, and `sort` and `filter` take the related model's columns, as `sort(OrderItem::quantity, SortDirection::Desc)`;
- `store(input)`, `edit(key)`, `update(key, input)` and `view(key)` send the modals' requests, with a `FormData` of the related model;
- `call_action::<A>(key, input)` and `call_bulk_action::<A>(keys, input)` run a row or toolbar action, as `DetachAction` or `DeleteBulkAction`;
- `link::<A>(keys)` links records through `AttachAction` or `AssociateAction`, `linkable::<A>(search)` returns what the picker offers, and `options(field, search)` what a relationship select of the manager's form offers.

Every request checks the owner record as its page does: `view` as the View page does, and the others as the edit page does, so a write by a user who may not update the order answers `403`. A related record that isn't among the manager's records answers `404`, and so does a manager whose `is_visible` hides it for the owner.

## Test a nested resource

A [nested resource](../resources/nested-resources.md) lives under a record of its parent, which `under::<Parent>(key)` names before the resource's helper. Every helper that follows reaches that parent's records alone: a record of another parent answers `404` from its pages and its actions, and a save sent `from` its list goes back there with the danger toast `The record no longer exists, so nothing was saved.`.

## Open a create page with values

A resource's `create_url_with` builds the address of a create page that opens with [the values you give](../resources/linking.md) in its fields. It reads the request's panel and tenant as the panel's own code does, so a test builds it inside `scope`, which runs the test's own code as a request of the panel runs its code:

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

`scope` names no resource, so `app.halogen::<User>()` names the panel's user model. The page sends each field's starting value as its `default`, and a relationship field's label under `optionLabels`.

## See also

- Guide: [Test forms](forms.md)
- Guide: [Test authorization](authorization.md)
- Reference: [`halogen::testing`](reference.md)
- Concept: [The life of a write](../core-concepts/writes.md)
