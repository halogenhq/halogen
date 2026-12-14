---
title: "Build a page from fields, tables and widgets"
description: Build settings and reports from typed form input, related records, unique checks, uploads, scoped tables, actions and widgets.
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

Give staff a page where they can read the store settings and admins can save changes. A schema page can also show a report from an existing resource. Start with a [panel](../panels/index.md) and a [typed form](../forms/index.md).

## Write a settings page

Define `StoreSettings` as the input for `SettingsPage`. The Store section collects a name and support email. Shipping accepts an optional free shipping threshold. Both `mount` and `submit` use `Setting::current()` to work with the same settings row.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/1]{meta='title="src/admin/pages/settings.rs"'}

Register `.page::<SettingsPage>()`. Dropping the `Page` suffix gives **Settings** at `/admin/settings`. Use `SettingsPage::url()` to include tenant context or `url_in::<P>()` to target another panel.

`ActionResult::none()` keeps the page open with the default save confirmation. Return a different result for a custom notification or redirect. A validation failure preserves input and draws errors beside the fields.

## Separate reading from submitting

`AdminPolicy::view_panel` controls the navigation item and page. `authorize_submit` restricts saving to admins. Staff see the reason above a read-only form without **Save changes**. A direct submission returns `403` before the write.

| Method | Purpose | When omitted |
|---|---|---|
| `components` | Build `Form<Data>` | Required |
| `mount` | Load the starting values | Field defaults |
| `submit` | Save validated input | Read-only form |
| `authorize_submit` | Check save access | Anyone admitted to the page can submit |
| `heading`, `subheading`, `submit_label` | Set page and button text | Title, no subheading, **Save changes** |
| `header_actions` | Register page actions | No actions |
| `header_widgets`, `footer_widgets` | Place summaries | No widgets |
| `table` | Add a table below the form | No table |
| `navigation_badge` | Add an item count | No badge |

When panel transactions are enabled, each submit or header action runs in a transaction.

## Choose related records and check unique values

Use `ReceiveStockPage` to enter a product at the warehouse. The `Arrival` input holds its name, SKU, category and price. The page checks `ProductPolicy::create` and derives a slug from the name when saving.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/2]{meta='title="src/admin/pages/receive_stock.rs"'}

The [category select](../forms/relationship-select.md) gets choices from `GET /admin/receive-stock/fields/category_id/options`. Search uses `?search=`. [Dependent options](../forms/dependent-options.md) send parent values in `?parent=`. The category resource checks `view_any` and restricts both choices and submitted keys to its scope.

The options endpoint checks page and submit access. A hidden or locked field returns `403`. An unknown field returns `404`.

`Arrival` has no table. Use `unique_in(Product::sku)` to check the products table on its connection. A tenant-owned resource limits the check to that tenant. Use [`unique_in_where`](../forms/validation-rules.md#database-checks) to narrow it further.

A [file field](../forms/file-upload.md) sends the page slug as `page` to `POST /admin/uploads` under the same abilities. The token belongs to the page and field. Successful submission keeps the file. Failed submission discards it.

Boot identifies the field when it can't serve a rule or picker.

```text
ReceiveStockPage can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ReceiveStockPage can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `receive-stock` page's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

Replace `unique()` with a column-specific check. Keep option creation and editing on the related resource. Register that resource so the panel can apply its scope and policy.

## Show a table under the form

For a report without input fields, return `Form<()>` unchanged. `LowStockPage` uses `PageTable::resource` with a product table widget to show names, SKUs and stock below ten, lowest first.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/4]{meta='title="src/admin/pages/low_stock.rs"'}

The widget inherits resource scope, actions and record links. Here both the page and the table require `ProductPolicy::view_any`. On a page with broader access, users denied the table can still open the rest of the page.

Boot requires a registered resource for the model.

```text
the `low-stock` page's table lists the records of a model that the panel has no resource for: add that model's resource, whose table and policy the page's table follows
```

Use `PageTable::source` for a [table source](../tables/custom-data.md). Boot checks its supported sorts, searches and filters. Both kinds use `table[page]` and `table[sort]`. Table visits reload only the table and preserve form input.

## Add actions and widgets to the header

This shorter settings page shows a store name field and registers `ClearCache`. The file implements `PageAction<SettingsPage>` with no input and a confirmation before flushing the cache.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/6]{meta='title="src/admin/pages/settings.rs"'}

The `clear-cache` endpoint checks page access and the action's own admin check. Staff see no button and a direct request returns `403`.

Use `Widgets<User>` in `header_widgets` or `footer_widgets` with `add::<W>()` for widgets whose filters are `()`. Hidden widgets load nothing. Boot rejects the same widget in both placements because they share a prop.

## Word the heading and the button for the user

Add these three methods to the first `SettingsPage`. The heading uses the mounted store name when available. Staff see instructions to ask an admin, and admins see **Save the settings**.

::include[../../../rust/examples/shop/docs/pages/src/schema_pages.rs#pages/schema-pages/7]{meta='title="src/admin/pages/settings.rs"'}

The heading also changes the browser title. Use `navigation_label` for the sidebar. A wizard can label the final step's button separately.

## Place and generate the page

The page requires a policy and defaults to `crate::models::User`. Set the slug and title, plus a navigation label, icon, group, sort or parent. Titles and labels accept [catalog keys](../panels/languages.md#label-your-own-fields-from-a-catalog). Use `navigation = false` to keep only the routes.

Set `cluster`, `max_content_width`, `discussions` and `requires_tenant_subscription` on the declaration. For one panel, `page_with` accepts `PageOptions` for the slug, title, navigation placement and badge. A panel title overrides the user-specific heading.

Generate the typed input, mount and submit methods and a page test with the form option.

```sh
laravel make:halogen-page Settings --form
```

Use `--read-only` for mounted data alone or `--panel Warehouse` for another panel's module. For work on one product, declare a [record page](../resources/record-pages.md) with `resource = ProductResource, record`.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
