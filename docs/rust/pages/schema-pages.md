---
title: "Build a page from fields, tables and widgets"
description: Build settings pages and reports from typed form input, a store, related records, unique checks, uploads, scoped tables, actions and widgets.
type: how-to
related:
  - pages/custom-pages
  - forms/layout
  - widgets/table-widgets
  - actions/placing-actions
  - testing/pages-and-widgets
prerequisites:
  - panels
filament: Custom pages with a schema
---

A schema page is a [panel](../panels/index.md) screen built from the same fields, entries and layouts as a resource's [form](../../forms/index.md), over data that isn't a resource's record. Shop's staff read the store's settings on one, and only admins save them. Another shows a report of products from their resource.

## Write a settings page

`#[halogen::page]` goes on an `impl halogen::Page` block. It declares the page's struct, `SettingsPage` here, and each method in the block is a hook of the `Page` trait, so a misspelt name or a wrong signature fails to compile.

`StoreSettings` is the page's data, a struct that derives `Input`. The Store section collects a name and a support email, and Shipping takes an optional free shipping threshold. `mount` and `submit` both read the one settings row through `Setting::current()`.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/1]{meta='title="src/admin/pages/settings.rs"'}

Register it with `.page::<SettingsPage>()` on the panel. The type's name without its `Page` suffix gives the title **Settings** and the URL `/admin/settings`. `SettingsPage::url()` returns that URL with the tenant, and `url_in::<W>()` its URL in the panel `W`.

`submit` receives the data that the fields' rules validated. `ActionResult::none()` keeps the page open with the toast **Saved.**, and another result names a toast of its own or a page to lead to. A validation failure keeps the input and shows each error beside its field.

## Separate reading from submitting

`AdminPolicy::view_panel` guards the page and its sidebar item, and `authorize_submit` keeps saving to admins. Staff see the form read-only, without **Save changes**, under the denial's message. A submit of theirs is a `403` before anything is written.

| Method | Purpose | Without it |
|---|---|---|
| `components` | Builds `Form<Data>` | Required |
| `mount` | `async`, the starting values as `Option<Data>` | The fields' defaults |
| `submit` | `async`, saves the validated data | A read-only form |
| `version` | `async`, the version of what `mount` reads, as `Option<String>` | Each save replaces the one before |
| `authorize_submit` | `async`, the save's `Access` | Everyone who opens the page submits |
| `heading`, `subheading`, `submit_label` | The page's and the button's text for the user | The title, no subheading, **Save changes** |
| `header_actions` | Page actions | No actions |
| `header_widgets`, `footer_widgets` | Widgets above and below the form | No widgets |
| `table` | `Option<PageTable>` below the form | No table |
| `navigation_badge` | `Option` of a future of the item's badge | No badge |
| `moderate_discussion` | `async`, who moderates the page's discussion | Nobody |

A [store](#read-and-save-through-a-store) gives the page its `mount`, `version` and `submit` instead.

The attribute implements the page's `PanelPage` from its arguments: the user, the slug, the title and the sidebar item, which a custom page and a dashboard declare through the same trait. It adds `type Data`, read from `components`, unless the block declares it, and an `authorize` that asks `policy`. A `fn title` or `fn navigation_label` in the block fails to compile with a message that names the argument to set instead.

When the panel's [`database_transactions`](../panels/configuration.md) is on, each submit and each header action runs in a transaction, unless the action [leaves it](../actions/write-an-action.md#call-a-service).

## Keep two admins from overwriting each other

Two admins may have the settings open at once. Give `SettingsPage` a `version`, such as the time of the row's last change, and the form sends it back with each save.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/settings-version]{meta='title="src/admin/pages/settings.rs"'}

When another save came first, the late one writes nothing. The form takes the other admin's values for the fields that this admin left alone, and asks which value to keep where both changed a field, as [an edit page does](../resources/stale-saves.md). Any text that changes with the data serves as a version, and a page whose `version` is `None` takes every save.

The page reads the version before `mount`, so a save between the two is a conflict rather than a lost change. A save that carries a version runs in a transaction, whatever the panel's setting, and reads `version` again inside it, where `lock_for_update` keeps another save waiting until this one ends.

The form sends the version under the name `version`. The boot refuses a page with a `version` whose form has a field of that name, and the attribute refuses a `version` without a `submit`.

With an [activity log](../resources/activity-log.md), each save that changes a field leaves an entry on the Activity page, and `without_activity_log` on the declaration leaves the page out. A field over a [`Secret`](../../forms/text-input.md#secret), or a `password` input, [never leaves its value](../resources/activity-log.md#keep-a-secret-out) in the log.

## Read and save through a store

A store reads a page's data and writes it, in a type of its own that implements [`PageStore`](https://docs.rs/halogen/latest/halogen/trait.PageStore.html). `store` on the declaration gives the page the store's `mount`, `version` and `save`. The page keeps its own form, policy, `authorize_submit`, header actions and the rest.

These settings also hold the payment gateway's key, in a nullable `text` column of the settings row. The model declares it as an [`Encrypted`](https://laravel.com/rust/docs/0.x/encryption#encrypting-model-columns), which the database stores encrypted and which never serializes:

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/gateway-key-column]{meta='title="src/models/setting.rs"'}

`SettingsStore` implements `PageStore<User>` over `StoreSettings`. `mount` reads the row with its decrypted key, `version` reads the row's last change with the row locked, and `save` writes the data that the form validated. `SettingsPage` names it in `store = SettingsStore`.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/settings-store]{meta='title="src/admin/pages/settings.rs"'}

The store's `mount` and `version` run where the page's hooks of those names would. `save` runs after validation, as `submit` does, and the page shows **Saved.** once it returns. A store whose `version` keeps its default, `None`, takes every save. One that returns a version gets the [merge of two saves](#keep-two-admins-from-overwriting-each-other).

The page's data holds the key as a [`Secret`](../../forms/text-input.md#secret). `mount` wraps the decrypted key in one, and `save` hands the text that `expose` returns to the model, whose `Encrypted` column encrypts it. The page never sends the key to the browser, a blank input keeps the key that `mount` gave, and the activity log stores `[redacted]` for it.

A page over a store takes those three hooks from the store alone, and a record page saves its record through its resource. The compiler refuses a `mount`, `version` or `submit` beside `store`, and `store` on a record page:

```text
a page over a store takes its `version` from the store: remove it here, or drop `store`
a record page saves its record through its resource, so it takes no `store`
```

## Choose related records and check unique values

`ReceiveStockPage` enters a product that arrives at the warehouse. Its `Arrival` input holds the name, SKU, category and price. The page asks `ProductPolicy::create`, and its `submit` derives the product's slug from the name.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/2]{meta='title="src/admin/pages/receive_stock.rs"'}

The [category select](../../forms/relationship-select.md) gets its choices from `GET /admin/receive-stock/fields/category_id/options`. A search sends `?search=`, and [dependent options](../../forms/expressions.md#dependent-options) send their parents' values in `?parent=`. The categories' resource asks `view_any`, and bounds both the choices and the submitted keys to its scope.

The options endpoint checks the page's access and its submit's. A hidden or locked field is a `403`, and an unknown field a `404`.

`Arrival` has no table of its own, so `unique_in(Product::sku)` names the column that the rule checks, on the products' connection. A resource that tenants own limits the check to the tenant, and [`unique_in_where`](../../forms/validation.md#database-checks) narrows it further.

A [file field](../../forms/file-upload.md) sends the page's slug as `page` to `POST /admin/uploads`, under the same abilities. The token belongs to the page and the field. A submit that succeeds keeps the file, and one that fails discards it.

The boot check names the field that can't serve its rule or its picker:

```text
ReceiveStockPage can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ReceiveStockPage can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `receive-stock` page's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

Replace `unique()` with `unique_in`. Leave creating and editing a category to its resource's pages, since a page's select opens no option form and no `table_select`. Register the related resource on the panel, so its scope and policy bound the choices.

## Show a table under the form

A report without input fields takes `Form<()>` as it is. `LowStockPage` returns `Some(PageTable::resource(..))` from `table`, with a product table widget that shows the name, SKU and stock of the products with fewer than ten units, lowest first.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/4]{meta='title="src/admin/pages/low_stock.rs"'}

The table keeps the resource's scope and its links to each record, and `record_actions()` on the widget adds its row actions. It shows to the users whom `ProductPolicy::view_any` lets list products, here the same users who open the page. On a page with wider access, a user whom the resource denies still sees the rest of the page.

The boot check needs a resource of the model on the panel:

```text
the `low-stock` page's table lists the records of a model that the panel has no resource for: add that model's resource, whose table and policy the page's table follows
```

`PageTable::source` shows the rows of a [table source](../tables/custom-data.md) in the same place, whose sorts, searches and filters the boot check verifies. Its rows have no record pages or actions. Either table keeps its state under `table` in the query string, as `table[page]=2`, and a visit of the table reloads it alone, keeping the form's input.

## Add actions and widgets to the header

This shorter settings page shows a store name field and registers `ClearCache`, a `PageAction<SettingsPage>` without input that asks for confirmation before it flushes the cache.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/6]{meta='title="src/admin/pages/settings.rs"'}

The `clear-cache` endpoint checks the page's access and the action's own `authorize`. Staff see no button, and a request of theirs is a `403`.

`header_widgets` and `footer_widgets` take `Widgets<User>`, with `add::<W>()` for each widget whose `Filters` is `()`. A widget that the user may not see loads nothing. The boot check refuses one widget in both places, since they share a prop.

## Word the heading and the button for the user

Add these three methods to the first `SettingsPage`. The heading takes the store's name when `mount` gave one. Staff read that they should ask an admin, and admins see **Save the settings** on the button.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/7]{meta='title="src/admin/pages/settings.rs"'}

The heading is the browser tab's title too. The sidebar item keeps the page's `title` unless `navigation_label` sets its text. A wizard labels its last step's button separately.

## Place and generate the page

The page needs a `policy`, and its user is `crate::models::User` unless `user` names another. The attribute's arguments set the slug and the title, and the sidebar item's label, icon, group, sort and parent. Titles and labels take words or [catalog keys](../panels/languages.md#label-your-own-fields-from-a-catalog). `navigation = false` keeps the routes without a sidebar item.

`store`, `cluster`, `max_content_width`, `discussions`, `without_activity_log` and `requires_tenant_subscription` go on the declaration too. To register the page in another panel with its own placement, `page_with` takes `PageOptions` for the slug, the title, the cluster, the sidebar item and its badge. A title set there replaces the heading for every user.

Generate the typed input, `mount`, `submit` and a page test with `--form`:

```sh
laravel make:halogen-page Settings --form
```

`--read-only` generates a page that shows its mounted data without a submit, and `--panel Warehouse` writes into that panel's module. For work on one product, declare a [record page](../resources/record-pages.md) on `impl halogen::RecordPage`.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [Validation rules](../../forms/validation.md#validation-rules)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
