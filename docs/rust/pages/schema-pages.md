---
title: "Build a page from fields, tables and widgets"
description: Build settings and reports from typed form input, a store, related records, unique checks, uploads, scoped tables, actions and widgets.
type: how-to
related:
  - pages/custom-pages
  - layouts/compose
  - widgets/table-widgets
  - actions/placing-actions
  - testing/pages-and-widgets
prerequisites:
  - panels
filament: Custom pages with a schema
---

Give staff a page where they read the store's settings and admins save changes. A schema page can also show a report from an existing resource. Start with a [panel](../panels/index.md) and a [typed form](../forms/index.md).

## Write a settings page

`#[halogen::page]` goes on the page's `impl halogen::Page`. Each method of the `impl` is a hook of the `Page` trait, so a misspelt one or a wrong signature fails to compile. Define `StoreSettings` as the input of `SettingsPage`. The Store section collects a name and a support email, and Shipping takes an optional free shipping threshold. `mount` and `submit` both read the one settings row through `Setting::current()`.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/1]{meta='title="src/admin/pages/settings.rs"'}

Register `.page::<SettingsPage>()`. Without its `Page` suffix, the type gives **Settings** at `/admin/settings`. `SettingsPage::url()` adds the tenant, and `url_in::<W>()` gives the page's URL in the panel `W`.

`ActionResult::none()` keeps the page open with the default confirmation. Return another result for a toast of your own or a redirect. A validation failure keeps the input and shows the errors beside the fields.

## Separate reading from submitting

`AdminPolicy::view_panel` guards the sidebar item and the page, and `authorize_submit` keeps saving to admins. Staff read the reason above a read-only form without **Save changes**, and a direct submit of theirs is a `403` before the write.

| Method | Purpose | Without it |
|---|---|---|
| `components` | Build `Form<Data>` | Required |
| `mount` | `async`, the starting values as `Option<Data>` | Field defaults |
| `submit` | `async`, save the validated input | Read-only form |
| `version` | `async`, the version of what `mount` reads, as `Option<String>` | Each save replaces the one before |
| `authorize_submit` | `async`, the save's `Access` | Anyone admitted to the page submits |
| `heading`, `subheading`, `submit_label` | Page and button text | Title, no subheading, **Save changes** |
| `header_actions` | Page actions | No actions |
| `header_widgets`, `footer_widgets` | Summaries | No widgets |
| `table` | `Option<PageTable>` below the form | No table |
| `navigation_badge` | `Option` of a future of the item's badge | No badge |
| `moderate_discussion` | `async`, who moderates the page's discussion | Nobody |

A [store](#read-and-save-through-a-store) gives the page its `mount`, `version` and `submit` instead. The attribute implements the page's `PanelPage` from its arguments: its user, its slug, its title and its sidebar item, which a custom page and a dashboard declare in the same trait. It adds the data type and the ability to the `impl`, unless the `impl` writes `type Data` itself. A `fn title` or `fn navigation_label` in the `impl` fails to compile with a message that names the argument to use. When the panel's [`database_transactions`](../panels/configuration.md) is on, each submit and each header action runs in a transaction, unless the action [leaves it](../actions/write-an-action.md#call-a-service).

## Keep two admins from overwriting each other

Two admins may have the settings open at once. Give `SettingsPage` a `version`, such as the time of the row's last change, and the form sends it back with each save.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/settings-version]{meta='title="src/admin/pages/settings.rs"'}

When another save came first, the late one writes nothing. The form takes the other admin's changes to the fields that this one left alone, and asks which value to keep where both changed a field, as [an edit page does](../resources/stale-saves.md). Any text that changes with the data serves as a version. A page whose `version` is `None` takes every save.

A save that carries a version runs in a transaction, whatever the panel's setting, and reads `version` again inside it. `lock_for_update` keeps another save waiting until this one ends. The form sends the version under the name `version`, so no field of the page can have that name.

With an [activity log](../resources/activity-log.md), each save that changes a field leaves an entry on the Activity page, which `without_activity_log` on the declaration turns off. A field over a [`Secret`](../forms/text-input.md#secret), or a `password` input, [never leaves its value](../resources/activity-log.md#keep-a-secret-out) in the log.

## Read and save through a store

A store reads a page's data and writes it, in a type of its own that implements [`PageStore`](https://docs.rs/halogen/latest/halogen/trait.PageStore.html). `store` on the declaration gives the page its `mount`, `version` and `submit` from the store, and the page keeps its own form, policy, `authorize_submit`, header actions and the rest.

These settings also hold the payment gateway's key, in a nullable `text` column of the settings row. The model declares it as an [`Encrypted`](https://laravel.com/rust/docs/0.x/encryption#encrypting-model-columns), which the database stores encrypted and which never serializes:

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/gateway-key-column]{meta='title="src/models/setting.rs"'}

`SettingsStore` implements `PageStore<User>` over `StoreSettings`. `mount` reads the row with its decrypted key, `version` reads the row's last change with the row locked, and `save` writes the data that the form validated. `SettingsPage` names it in `store = SettingsStore`.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/settings-store]{meta='title="src/admin/pages/settings.rs"'}

The store's `mount` and `version` run as the page's hooks of those names do, and `save` as its `submit` does: after validation, with **Saved.** once it returns. A save that carries the version reads `version` again in its transaction, so when another admin saved first, the form merges both saves, as [above](#keep-two-admins-from-overwriting-each-other). A store that keeps the default `version`, `None`, takes every save.

The page's data holds the key as a [`Secret`](../forms/text-input.md#secret). `mount` wraps the decrypted key in one, and `save` hands the text that `expose` returns to the model, whose `Encrypted` column encrypts it. The page never sends the key to the browser, a blank input keeps the key that `mount` gave, and the activity log stores `[redacted]` for it.

A page over a store takes those three hooks from the store alone, and a record page saves its record through its resource. The compiler refuses a `mount`, `version` or `submit` beside `store`, and `store` on a record page:

```text
a page over a store takes its `version` from the store: remove it here, or drop `store`
a record page saves its record through its resource, so it takes no `store`
```

## Choose related records and check unique values

`ReceiveStockPage` enters a product at the warehouse. Its `Arrival` input holds the name, SKU, category and price. The page checks `ProductPolicy::create` and derives a slug from the name when it saves.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/2]{meta='title="src/admin/pages/receive_stock.rs"'}

The [category select](../forms/relationship-select.md) gets its choices from `GET /admin/receive-stock/fields/category_id/options`. A search sends `?search=`, and [dependent options](../forms/dependent-options.md) send their parents' values in `?parent=`. The category resource checks `view_any`, and bounds both the choices and the submitted keys to its scope.

The options endpoint checks the page's access and its submit's. A hidden or locked field is a `403`, and an unknown field a `404`.

`Arrival` has no table of its own. `unique_in(Product::sku)` checks the products table on its connection, and a tenant-owned resource limits the check to the tenant. [`unique_in_where`](../forms/validation-rules.md#database-checks) narrows it further.

A [file field](../forms/file-upload.md) sends the page's slug as `page` to `POST /admin/uploads`, under the same abilities. The token belongs to the page and the field. A submit that succeeds keeps the file, and one that fails discards it.

The boot check names the field that can't serve a rule or a picker.

```text
ReceiveStockPage can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ReceiveStockPage can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `receive-stock` page's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

Replace `unique()` with a check of one column. Keep the creating and editing of options on the related resource, and register that resource, so the panel applies its scope and policy.

## Show a table under the form

A report without input fields returns `Form<()>` as it is. `LowStockPage` returns `Some(PageTable::resource(..))` with a product table widget, which shows the names, SKUs and stock below ten, lowest first.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/4]{meta='title="src/admin/pages/low_stock.rs"'}

The widget keeps the resource's scope, actions and record links. Here the page and the table both need `ProductPolicy::view_any`. On a page with wider access, a user whom the table denies still opens the rest of the page.

The boot check needs a registered resource of the model.

```text
the `low-stock` page's table lists the records of a model that the panel has no resource for: add that model's resource, whose table and policy the page's table follows
```

`PageTable::source` shows a [table source](../tables/custom-data.md), whose sorts, searches and filters the boot check verifies. Both kinds take `table[page]` and `table[sort]`. A visit of the table reloads the table alone and keeps the form's input.

## Add actions and widgets to the header

This shorter settings page shows a store name field and registers `ClearCache`, a `PageAction<SettingsPage>` without input that confirms before it flushes the cache.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/6]{meta='title="src/admin/pages/settings.rs"'}

The `clear-cache` endpoint checks the page's access and the action's own admin check. Staff see no button, and a direct request of theirs is a `403`.

`header_widgets` and `footer_widgets` take `Widgets<User>`, with `add::<W>()` for the widgets whose filters are `()`. A hidden widget loads nothing. The boot check refuses one widget in both places, since they share a prop.

## Word the heading and the button for the user

Add these three methods to the first `SettingsPage`. The heading takes the store's name when `mount` gave one. Staff read that they should ask an admin, and admins see **Save the settings**.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/7]{meta='title="src/admin/pages/settings.rs"'}

The heading is the browser's title too, and the page's `title` stays its sidebar item's text unless `navigation_label` words it. A wizard labels its last step's button separately.

## Place and generate the page

The page needs a policy, and its user is `crate::models::User` unless `user` names another. The arguments set the slug and the title, and the sidebar item's label, icon, group, sort and parent. Titles and labels take words or [catalog keys](../panels/languages.md#label-your-own-fields-from-a-catalog). `navigation = false` keeps the routes without a sidebar item.

`store`, `cluster`, `max_content_width`, `discussions`, `without_activity_log` and `requires_tenant_subscription` go on the declaration too. For one panel, `page_with` takes `PageOptions` for the slug, the title, the navigation placement and the badge, and a panel's title overrides the heading for the user.

Generate the typed input, `mount`, `submit` and a page test with the form option.

```sh
laravel make:halogen-page Settings --form
```

`--read-only` generates a page of mounted data alone, and `--panel Warehouse` writes into another panel's module. For work on one product, declare a [record page](../resources/record-pages.md) on `impl halogen::RecordPage`.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
