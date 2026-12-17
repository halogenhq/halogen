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

`halogen.NewPage` takes the struct that the page edits as its type argument, then the title and the ability that opens the page. Define `StoreSettings` as the data of `SettingsPage`. The Store section collects a name and a support email, and Shipping takes an optional free shipping threshold. `MountFunc` and `SubmitFunc` both read the one settings row through `models.CurrentSetting`.

::include[../../../go/examples/shop/admin/settings.go#pages/schema-pages/1]{meta='title="admin/settings.go"'}

Register it with the panel's `Pages(SettingsPage())`. The title gives **Settings** at `/admin/settings`. The page's `URL(ctx)` adds the tenant, and `URLIn(ctx, panel)` gives its URL in another panel.

A `nil` notification keeps the page open with the toast **Saved.** Return a `*halogen.Notification` for a toast of your own, and set `RedirectFunc` to lead the user elsewhere after the save. A validation failure keeps the input and shows the errors beside the fields.

## Separate reading from submitting

`policies.ViewPanel` guards the sidebar item and the page, and `SubmitFor(policies.UpdateSettings)` keeps saving to admins. Staff read the reason above a read-only form without **Save changes**, and a direct submit of theirs is a `403` before the write.

| Setter | Purpose | Without it |
|---|---|---|
| `Form` | Build the form over a probe of the data | No form |
| `MountFunc` | The starting values as a pointer to the data, or `nil` | Field defaults |
| `SubmitFunc` | Save the validated data | Read-only form |
| `VersionFunc` | The version of what `MountFunc` reads, as text | Each save replaces the one before |
| `SubmitFor` | The save's ability | Anyone admitted to the page submits |
| `HeadingFunc`, `SubheadingFunc`, `SubmitLabelFunc` | Page and button text for the user | Title, no subheading, **Save changes** |
| `HeaderActions` | Page actions | No actions |
| `HeaderWidgets`, `FooterWidgets` | Widgets above and below the form | No widgets |
| `Table` | A `*halogen.SourceTable` below the form | No table |
| `NavigationBadgeFunc` | The sidebar item's badge | No badge |
| `ModerateDiscussionFor` | Who moderates the page's discussion | Nobody |

A [store](#read-and-save-through-a-store) gives the page its `MountFunc`, `VersionFunc` and `SubmitFunc` instead. The form's pointers name fields of the data by their JSON names, so give each a `json` tag in snake case. When the panel's [`DatabaseTransactions`](../panels/configuration.md) is on, each submit and each header action runs in a transaction, unless the action [leaves it](../actions/write-an-action.md#call-a-service).

## Keep two admins from overwriting each other

Two admins may have the settings open at once. Give `SettingsPage` a `VersionFunc` that returns a version, such as the time of the row's last change, and the form sends it back with each save.

::include[../../../go/examples/shop/docs/pages/schema-pages/admin/version.go#pages/schema-pages/settings-version]{meta='title="admin/settings.go"'}

When another save came first, the late one writes nothing. The form takes the other admin's changes to the fields that this one left alone, and asks which value to keep where both changed a field, as [an edit page does](../resources/stale-saves.md). Any text that changes with the data serves as a version. A page whose version is empty takes every save.

A save that carries a version runs in a transaction, whatever the panel's setting, and calls `VersionFunc` again inside it. `LockForUpdate` keeps another save waiting until this one ends. The form sends the version under the name `version`, and the boot refuses a field of that name.

With an [activity log](../resources/activity-log.md), each save that changes a field leaves an entry on the Activity page, which the page's `WithoutActivityLog` turns off. A field over a [`form.Secret`](../forms/text-input.md#secret), or a `Password` input, [never leaves its value](../resources/activity-log.md#keep-a-secret-out) in the log.

## Read and save through a store

A store reads a page's data and writes it, in a type of its own that implements [`halogen.PageStore`](https://pkg.go.dev/halogenhq.dev/halogen#PageStore). `Page.Store` sets the page's `MountFunc`, `VersionFunc` and `SubmitFunc` to the store's `Mount`, `Version` and `Save`, and the page keeps its own form, `SubmitFor`, header actions and the rest.

These settings also hold the payment gateway's key, in a nullable `text` column of the settings row. The model declares it as a [`crypt.Encrypted[string]`](https://laravel.com/go/docs/0.x/encryption#encrypting-model-columns), which the database stores encrypted and which refuses to encode as JSON:

::include[../../../go/examples/shop/docs/pages/schema-pages/models/setting.go#pages/schema-pages/gateway-key-column]{meta='title="models/setting.go"'}

`SettingsStore` implements `PageStore[StoreSettings, models.User]`. `Mount` reads the row with its decrypted key, `Version` reads the row's last change with the row locked, and `Save` writes the data that the form validated. `SettingsPage` hands it to `Store`.

::include[../../../go/examples/shop/docs/pages/schema-pages/store/settings.go#pages/schema-pages/settings-store]{meta='title="admin/settings.go"'}

The store's `Mount` and `Version` run as the functions of `MountFunc` and `VersionFunc` do, and `Save` as the function of `SubmitFunc` does: after validation, with **Saved.** once it returns `nil`. A save that carries the version calls `Version` again in its transaction, so when another admin saved first, the form merges both saves, as [above](#keep-two-admins-from-overwriting-each-other). A store whose `Version` returns an empty string takes every save.

The page's data holds the key as a [`*form.Secret`](../forms/text-input.md#secret). `Mount` wraps the decrypted key in one, and `Save` hands the text that `Expose` returns to `model.Update`, which encrypts it for the `crypt.Encrypted` column. The page never sends the key to the browser, a blank input keeps the key that `Mount` gave, and the activity log stores `[redacted]` for it.

A page over a store takes those three from the store alone. `laravel.New` refuses a page that calls `MountFunc`, `VersionFunc` or `SubmitFunc` beside `Store`, before it or after it:

```text
halogen: the settings page takes its mount, version and save from its Store, which its MountFunc would replace: remove it, or the Store
```

A record page saves its record through its resource, and has no `Store`.

## Choose related records and check unique values

`ReceiveStockPage` enters a product at the warehouse. Its `Arrival` data holds the name, SKU, category and price. The page checks `policies.CreateProduct` and derives a slug from the name when it saves.

::include[../../../go/examples/shop/docs/pages/schema-pages/admin/receive_stock.go#pages/schema-pages/2]{meta='title="admin/receive_stock.go"'}

`Arrival` declares `Category` as a `belongs_to`, as a model does, and `Relationship` reads the category's model from it. The category select gets its choices from `GET /admin/receive-stock/fields/category_id/options`. A search sends `?search=`, and [dependent options](../forms/dependent-options.md) send their parents' values in `?parent=`. The categories resource checks `ViewAny`, and bounds both the choices and the submitted keys to its scope.

The options endpoint checks the page's access and its submit's. A hidden or locked field is a `403`, and an unknown field a `404`.

`Arrival` has no table of its own. `UniqueIn` checks the products' `sku` column on their connection, and a resource that tenants own limits the check to the tenant. [`UniqueInWhere`](../forms/validation-rules.md#database-checks) narrows it further.

A [file field](../forms/file-upload.md) sends the page's slug as `page` to `POST /admin/uploads`, under the same abilities. The token belongs to the page and the field. A submit that succeeds keeps the file, and one that fails discards it.

The boot check names the field that can't serve a rule or a picker.

```text
halogen: the receive-stock page: its form can't have the unique rule of sku, which needs a table: name the column that it checks, as in UniqueIn(func(p *models.Product) *string { return &p.SKU }), or with UniqueInWhere in place of UniqueWhere
halogen: the admin panel's receive-stock page: its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

Replace `Unique` with a check of one column, and register the related resource, so the panel applies its scope and policy. A page's select opens no option form and no table: the boot refuses `CreateOptionForm`, `EditOptionForm` and `TableSelect` on it, so create and edit the options on their own resource.

## Show a table under the form

A report without input fields takes `struct{}` as its data and no `Form`. `LowStockPage` places a [table widget](../widgets/table-widgets.md) in its footer, which shows the products with fewer than ten units, lowest first.

::include[../../../go/examples/shop/docs/pages/schema-pages/admin/low_stock.go#pages/schema-pages/4]{meta='title="admin/low_stock.go"'}

The widget keeps the products resource's scope and shows the columns of its table that `Columns` names. `RecordActions` offers its row actions. Here the page and the table both need `policies.ViewAnyProducts`. On a page with wider access, a user whom the resource denies still opens the rest of the page. A panel without a resource of the model shows the widget to nobody.

`Table` shows a [table source](../tables/custom-data.md) in the same place, whose sorts, searches and filters the boot check verifies. The widget keeps its query string under its name, as `low-stock[page]`, and the source table under `table`, as `table[sort]`. A visit of either table reloads that table alone and keeps the form's input.

## Add actions and widgets to the header

This shorter settings page shows a store name field and registers `ClearCache`, a page action without input that confirms before it flushes the cache.

::include[../../../go/examples/shop/docs/pages/schema-pages/admin/settings.go#pages/schema-pages/6]{meta='title="admin/settings.go"'}

The `clear-cache` endpoint checks the page's access and the action's own admin check. Staff see no button, and a direct request of theirs is a `403`.

`HeaderWidgets` and `FooterWidgets` take the items that `widgets.New` returns, for the widgets whose filters are `struct{}`. A hidden widget loads nothing. The boot check refuses one widget in both places, since they share a prop.

## Word the heading and the button for the user

Add these three setters to the first `SettingsPage`. The heading takes the store's name when `MountFunc` gave one. Staff read that they should ask an admin, and admins see **Save the settings**.

::include[../../../go/examples/shop/docs/pages/schema-pages/admin/wording.go#pages/schema-pages/7]{meta='title="admin/settings.go"'}

The heading is the browser's title too, and the page's title stays its sidebar item's text unless `NavigationLabel` words it. `Subheading` and `SubmitLabel` set one text for every user. A wizard labels its last step's button separately.

## Place and generate the page

`Slug` replaces the slug that the title gives. `NavigationLabel`, `NavigationIcon`, `NavigationGroup` and `NavigationSort` set the sidebar item. Titles and labels take words or [catalog keys](../panels/languages.md#label-your-own-fields-from-a-catalog). `WithoutNavigation` keeps the routes without a sidebar item.

`Cluster`, `MaxContentWidth`, `Discussions`, `WithoutActivityLog` and `RequiresTenantSubscription` go on the page too. `SettingsPage` returns a page of its own on each call, so another panel can register the same function with its own slug, label or badge.

Generate the data, `MountFunc`, `SubmitFunc` and a page test with the form option.

```sh
laravel make:halogen-page Settings --form
```

`--read-only` generates a page of mounted data alone, and `--dir` writes into another panel's package. For work on one product, declare a [record page](../resources/record-pages.md) with `panels.NewRecordPage`.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- How-to: [Place actions on pages](../actions/placing-actions.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
