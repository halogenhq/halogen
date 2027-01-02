---
title: Custom Pages
description: Build a settings page from fields, tables and widgets, or draw a page of your own.
---

## Introduction

Not every page is a list of records. A page may hold a form, a table or a report, such as the settings of a store. You build it from the same fields, tables and widgets as a resource, so you don't write any frontend code.

This command creates a page with a form:

:::rust
```bash
laravel make:halogen-page Settings --form
```
:::

:::go
```bash
laravel make:halogen-page Settings --form
```
:::

:::php
```bash
php artisan make:halogen-page Settings --form
```
:::

If the page only shows values, use `--read-only` instead of `--form`. To create it in another panel, add :rust[`--panel Warehouse`]:go[`--dir warehouse`]:php[`--panel=warehouse`].

In our store, everyone on the team may read the settings, and admins may change them:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/1]{meta='title="src/admin/pages/settings.rs" preview="A settings form with a Store section holding a store name and a support email, and a Shipping section holding a dollar amount."'}

::include[../../go/examples/shop/admin/settings.go#panels/pages/1]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Settings/SettingsPage.php#panels/pages/1]{meta='title="app/Admin/Pages/SettingsPage.php"'}

::include[../../php/examples/shop/docs/app/CustomPages/Settings/StoreSettings.php#panels/pages/1]{meta='title="app/Admin/Pages/StoreSettings.php"'}

::::php
The abilities belong to your [policies and gates](../users/policies.md). The page asks for `open-admin`, which opens the panel, and a save asks for `change-settings`. Define the second one in your own provider:

::include[../../php/examples/shop/docs/app/CustomPages/Settings/AppServiceProvider.php#panels/pages/1]{meta='title="app/Providers/AppServiceProvider.php"'}
::::

:rust[Register the page on the panel with `page`.]:go[Register the page on the panel with `Pages`.]:php[A panel that [discovers `app/Admin`](index.md#adding-pages-to-a-panel) finds the page by itself. In any other panel, register it with `pages`.] It gets an address and an item in the sidebar, both named after the page.

For settings that your code reads in one call, use the [Settings plugin](https://halogenhq.dev/plugins/settings). It saves them in one table, and your team edits each group on a page.

To scan a barcode into a field, or to open a record by its code, use the [Barcodes plugin](https://halogenhq.dev/plugins/barcodes). It also prints labels.

If you need something that fields can't do, such as shipping an order with one scan, you may [draw the page yourself](#custom-pages).

## Building the form [#schema-pages]

The form belongs to a :rust[struct]:go[struct]:php[class] of your own, with one :rust[member]:go[member]:php[constructor parameter or public property] for each field. The page works in three steps:

:::rust
1. `components` lists the fields. You may use every [field and layout](../forms/index.md) that a resource has.
2. `mount` returns the values that the form starts with. Without it, the fields start with their defaults.
3. `submit` receives the values once they are valid, and saves them.
:::

:::go
1. `Form` lists the fields. You may use every [field and layout](../forms/index.md) that a resource has.
2. `MountFunc` returns the values that the form starts with. Without it, the fields start with their defaults.
3. `SubmitFunc` receives the values once they are valid, and saves them.
:::

:::php
1. `form` lists the fields. You may use every [field and layout](../forms/index.md) that a resource has.
2. `mount` returns the values that the form starts with. Without it, the fields start with their defaults.
3. `submit` receives the values once they are valid, and saves them in a database transaction. Its parameter names your own class.
:::

Without :rust[`submit`]:go[`SubmitFunc`]:php[`submit`], the form is read-only and has no button. :php[Such a page extends `Page` instead of `FormPage`.]

After a save, the user sees "Saved" and stays on the page. :rust[You may show another message by returning an [action result](../actions/results-and-undo.md).]:go[You may show another message by returning a [notification](notifications.md).]:php[You may show another message by returning a `Notification` from `submit`.] If you :rust[return]:go[return]:php[throw] an error that is meant for the user, such as a `409` with a message, they see that message and keep what they typed.

### Leading to another page after a save

You may send the user to another page once they have saved. :rust[Add `redirect` to the result that `submit` returns.]:go[Return its address from `RedirectFunc`, which receives the user and the submitted values.]:php[Add a `redirectUrl` method, which receives the submitted values and returns the address.] In this example, they go to the list of products:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/redirect]{meta='title="src/admin/pages/receive_stock.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/placement.go#panels/pages/redirect]{meta='title="admin/receive_stock.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Redirect/ReceiveStockPage.php#panels/pages/redirect]{meta='title="app/Admin/Pages/ReceiveStockPage.php"'}

### Choosing related records and checking unique values

A page isn't tied to a model, so Halogen can't tell which table a field belongs to. For a value that must be unique, name the column using :rust[`unique_in`]:go[`UniqueIn`]:php[`uniqueIn`]. :rust[For a [relationship select](../forms/relationship-select.md), name the relationship and the column to show]:go[For a [relationship select](../forms/relationship-select.md), name the relationship and the column to show]:php[To let the user choose a [related record](../forms/relationship-select.md), pass its model and the column to show to `Select::records`]:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/2]{meta='title="src/admin/pages/receive_stock.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/receive_stock.go#panels/pages/2]{meta='title="admin/receive_stock.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Receiving/Arrival.php#panels/pages/2]{meta='title="app/Admin/Pages/Arrival.php"'}

::include[../../php/examples/shop/docs/app/CustomPages/Receiving/ReceiveStockPage.php#panels/pages/2]{meta='title="app/Admin/Pages/ReceiveStockPage.php"'}

The panel must have a resource for the related records, categories in this case. If only some rows count for the unique check, use :rust[`unique_in_where`]:go[`UniqueInWhere`]:php[`uniqueInWhere`].

You may search in such a select. You can't create or edit an option from it, or choose from a table, because :rust[`create_option_form`]:go[`CreateOptionForm`]:php[`createOptionForm`], :rust[`edit_option_form`]:go[`EditOptionForm`]:php[`editOptionForm`] and :rust[`table_select`]:go[`TableSelect`]:php[`tableSelect`] don't work on a page.

## Choosing who may open and save [#access]

The access rule :rust[in `policy`]:go[you pass to `NewPage`]:php[that `ability` names] decides who may open the page. Users it refuses don't see the item in the sidebar, and get a `403` response if they open the address.

By default, everyone who may open the page may also save it. To limit that, use :rust[`authorize_submit`]:go[`SubmitFor`]:php[`submitAbility`], as the settings page above does. Other users then see the values without being able to change them, with your message above the form. Halogen checks the rule again when the form is sent.

:::go
Halogen names the access rule after your function when it [lists the panel's abilities](../users/authorization.md). You may give it another name with `AccessAbility`.
:::

:::php
If a policy holds the ability, name its model in `abilityModel`. The page that receives stock does this: it asks the policy of `Product` for `create`.
:::

## Saving safely

### Noticing changes by someone else

Two admins may have the settings open at the same time. By default, the last one to save wins. To avoid that, return a value that changes with every save from :rust[`version`]:go[`VersionFunc`]:php[`version`], such as the time of the last update:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/settings-version]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/version.go#panels/pages/settings-version]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Version/SettingsPage.php#panels/pages/settings-version]{meta='title="app/Admin/Pages/SettingsPage.php"'}

If someone else saved in the meantime, Halogen writes nothing. The form takes over the other person's changes and asks the user to choose where both changed the same field.

Halogen reads the version again inside a database transaction. Lock the row there, as this example does, so that a second save waits for the first.

:::rust
If you want every save on the panel to run in a transaction, turn on [database transactions](../reference/panel-methods.md).
:::

:::go
If you want every save on the panel to run in a transaction, turn on [database transactions](../reference/panel-methods.md).
:::

### Keeping loading and saving together

If a page has a lot of code for loading and saving, you may move that code into a store. The page then only says what users see.

Our store takes payments with a secret key, so the database keeps it encrypted:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/gateway-key-column]{meta='title="src/models/setting.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/models/setting.go#panels/pages/gateway-key-column]{meta='title="models/setting.go"'}

::include[../../php/examples/shop/docs/models/Setting.php#panels/pages/gateway-key-column]{meta='title="app/Models/Setting.php"'}

::::php
The store is a plain class. Laravel's container gives it to the page's constructor, so the page's `mount`, `version` and `submit` only call it:

::include[../../php/examples/shop/docs/app/CustomPages/Store/StoreSettings.php#panels/pages/settings-store]{meta='title="app/Admin/Pages/StoreSettings.php"'}

::include[../../php/examples/shop/docs/app/CustomPages/Store/SettingsStore.php#panels/pages/settings-store]{meta='title="app/Admin/Pages/SettingsStore.php"'}

::include[../../php/examples/shop/docs/app/CustomPages/Store/SettingsPage.php#panels/pages/settings-store]{meta='title="app/Admin/Pages/SettingsPage.php"'}

The page never loads the key, so the browser doesn't receive it. The field is empty when the form opens, and `save` keeps the current key when the field comes back empty.
::::

:::rust
A store is a `PageStore` with three methods:

- `mount` returns the values that the form starts with, or `None` for the defaults.
- `version` returns a value that changes with every save. Leave it out if the last save may win.
- `save` receives the valid values and writes them.

The page uses the store with `store`:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/settings-store]{meta='title="src/admin/pages/settings.rs"'}

A `Secret` is never sent to the browser. The field is empty when the form opens, and leaving it empty keeps the current key. Call `expose` only where you write the value.

A page with a store can't have its own `mount`, `version` or `submit`.
:::

:::go
A store is a `halogen.PageStore` with three methods:

- `Mount` returns the values that the form starts with, or `nil` for the defaults.
- `Version` returns a value that changes with every save. Return an empty text if the last save may win.
- `Save` receives the valid values and writes them.

The page uses the store with `Store`:

::include[../../go/examples/shop/docs/panels/pages/schema-pages/store/settings.go#panels/pages/settings-store]{meta='title="admin/settings.go"'}

A `form.Secret` is never sent to the browser. The field is empty when the form opens, and leaving it empty keeps the current key. Call `Expose` only where you write the value.

A page with a store can't have its own `MountFunc`, `VersionFunc` or `SubmitFunc`.
:::

## Adding a table [#tables]

A page may show a list below its form. In this example, the page has no form at all, and lists the products that are running out:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/4]{meta='title="src/admin/pages/low_stock.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/low_stock.go#panels/pages/4]{meta='title="admin/low_stock.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Report/LowStock.php#panels/pages/4]{meta='title="app/Admin/Widgets/LowStock.php"'}

::include[../../php/examples/shop/docs/app/CustomPages/Report/LowStockPage.php#panels/pages/4]{meta='title="app/Admin/Pages/LowStockPage.php"'}

:::rust
The page uses the table of the product resource. You may choose the `columns`, narrow the records with `scope` and set a `default_sort`. The rows have no actions unless you turn them on with `record_actions`. Users who may not list products don't see it.
:::

:::go
The page shows the table of the product resource as a widget below the form. You may choose the `Columns`, narrow the records with `Scope` and set a `DefaultSort`. The rows have no actions unless you turn them on with `RecordActions`. Users who may not list products don't see it.
:::

:::php
The page shows the table of the product resource as a [widget](../widgets/index.md) below the form. You may choose the `columns`, narrow the records with `queryUsing` and set a `defaultSort`. The rows have no actions unless you turn them on with `recordActions`. Users who may not list products don't see it.
:::

If your rows come from another service, pass a [custom data source](../tables/custom-data.md) to :rust[`PageTable::source`]:go[the page's `Table` method]:php[the page, by returning its class from `table`]. Such rows have no actions.

To run actions on them, make the service a [resource with its own data source](../resources/custom-data-sources.md). You then show its table as above, with :rust[`PageTable::resource` and `record_actions`]:go[a table widget and `RecordActions`]:php[a table widget and `recordActions`], and may [leave the resource out of the sidebar](../resources/labels-and-urls.md#hiding-an-item).

## Adding widgets

You may show [widgets](../widgets/index.md) above and below the content using :rust[`header_widgets`]:go[`HeaderWidgets`]:php[`headerWidgets`] and :rust[`footer_widgets`]:go[`FooterWidgets`]:php[`footerWidgets`]:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/widgets]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/placement.go#panels/pages/widgets]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Widgets/SettingsPage.php#panels/pages/widgets]{meta='title="app/Admin/Pages/SettingsPage.php"'}

## Adding buttons to the header

You may put [actions](../actions/index.md) beside the title using :rust[`header_actions`]:go[`HeaderActions`]:php[`headerActions`]. An action has its own access rule. Here, only admins may clear the cache, and they confirm it first:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/6]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/settings.go#panels/pages/6]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Header/SettingsPage.php#panels/pages/6]{meta='title="app/Admin/Pages/SettingsPage.php"'}

::include[../../php/examples/shop/docs/app/CustomPages/Header/ClearCache.php#panels/pages/6]{meta='title="app/Admin/Pages/ClearCache.php"'}

## Changing the texts

Three texts of the page may depend on the user and on the :rust[loaded]:go[loaded]:php[saved] values:

- :rust[`heading`]:go[`HeadingFunc`]:php[`title`] :rust[replaces the title at the top of the page, which is otherwise the page's title.]:go[replaces the title at the top of the page, which is otherwise the page's title.]:php[sets the title, which is otherwise the page's name. The sidebar item shows it too, unless you set `navigationLabel`.]
- :rust[`subheading`]:go[`SubheadingFunc`]:php[`subheading`] adds a line below it.
- :rust[`submit_label`]:go[`SubmitLabelFunc`]:php[`submitLabel`] changes the button, which otherwise says "Save changes".

In this example, the title has the name of the store, and staff see whom to ask:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/7]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/wording.go#panels/pages/7]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Texts/SettingsPage.php#panels/pages/7]{meta='title="app/Admin/Pages/SettingsPage.php"'}

:::go
If a text is always the same, use `Subheading` and `SubmitLabel` instead.
:::

## Changing the address, item and width

You may set the address of the page, how its sidebar item looks and how wide it is:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/page-options]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/placement.go#panels/pages/page-options]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Placement/SettingsPage.php#panels/pages/page-options]{meta='title="app/Admin/Pages/SettingsPage.php"'}

These options work as they do for a resource. The [navigation page](navigation.md) explains groups, [clusters](navigation.md#clusters), counts and hiding an item. The [appearance page](appearance.md#layout) explains widths.

:::rust
A count on the item comes from `navigation_badge`. A page may also have a `navigation_parent_item` and a `navigation_active_icon`. If the options differ between panels, set them [when you register the page](index.md#sharing-a-page-between-panels).
:::

:::go
A count on the item comes from `NavigationBadgeFunc`. If the page belongs to a plugin, `Placement` puts it where the application chose.
:::

:::php
A count on the item comes from [`navigationBadge`](navigation.md#showing-a-count). A page may also have a `navigationParentItem` and a `navigationActiveIcon`.
:::

If your panel keeps an [activity log](../resources/activity-log.md), it records each save that changes a field. To leave the page out, :rust[use `without_activity_log`]:go[use `WithoutActivityLog`]:php[return `false` from `hasActivityLog`].

If your panel is for paying tenants, you may keep the page for those with a [subscription](../users/tenant-domains-and-billing.md). :rust[Use `requires_tenant_subscription`. Set it to `false` to open a page to everyone in a panel that requires one.]:go[Use `RequiresTenantSubscription`. Use `WithoutTenantSubscription` to open a page to everyone in a panel that requires one.]:php[Return `true` from `requiresTenantSubscription`. Return `false` to open a page to everyone in a panel that requires one.]

Your team may also [discuss a page](collaboration.md#discussions).

## Drawing the page yourself [#custom-pages]

If fields aren't enough, you may write the page as a component of your own, in the framework of [your panel's renderer](../getting-started/installation.md#choosing-a-renderer). The server still decides who may open it and what data it receives. This command creates both parts:

:::rust
```bash
laravel make:halogen-page ScanToShip --custom
```
:::

:::go
```bash
laravel make:halogen-page ScanToShip --custom
```
:::

:::php
```bash
php artisan make:halogen-page ScanToShip --custom
```
:::

With `--element`, you get a [custom element](../customization/custom-elements.md) instead of a component for the panel's renderer.

In this example, a packer scans a parcel and the page ships the order:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/custom-pages-1]{meta='title="src/admin/pages/scan_to_ship.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/admin/scan_to_ship.go#panels/pages/custom-pages-1]{meta='title="admin/scan_to_ship.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Scan/ScanToShipPage.php#panels/pages/custom-pages-1]{meta='title="app/Admin/Pages/ScanToShipPage.php"'}

::include[../../php/examples/shop/docs/app/CustomPages/Scan/ShipScanned.php#panels/pages/custom-pages-1]{meta='title="app/Http/Controllers/ShipScanned.php"'}

:::rust
The page has an address and a title, which come from `PanelPage`. `CustomPage` adds the name of the component, the access rule and `props`, the data that the component receives. Register it with `custom_page`.
:::

:::go
The definition gives the address, the title, the name of the component, the access rule and `Props`, the data that the component receives. Pass it to `NewCustomPage` and register the result with `CustomPages`.
:::

:::php
The page has a component, an access rule and `props`, the data that the component receives. Its address and title come from its name, like those of any page. If your panel doesn't [discover it](index.md#adding-pages-to-a-panel), register it with `pages`.
:::

The sidebar options are the ones above.

:::rust
You set them as constants and methods of `PanelPage`. `CustomPage` has the width in `MAX_CONTENT_WIDTH`, and also a `navigation_badge` and `header_actions`. For a page that needs a paying tenant, set `REQUIRES_TENANT_SUBSCRIPTION`.
:::

:::go
You set them on the value that `NewCustomPage` returns, which also has `Title`, `Cluster`, `Placement`, `MaxContentWidth` and `HeaderActions`. For a page that needs a paying tenant, use `RequiresTenantSubscription`, or `WithoutTenantSubscription` for an exception.
:::

:::php
A page you draw also has `maxContentWidth`, `navigationBadge` and `headerActions`. For a page that needs a paying tenant, return `true` from `requiresTenantSubscription`.
:::

### Answering the component

A handler answers what the component sends. In the example above, `ShipScanned` is one.

:::rust
Its `handle` method receives the user and the input, and what it returns goes back to the component as JSON. You add it to the page with `handlers.add` inside the page's `handlers`.

The handler's name is part of its address, so this one is at `/admin/scan-to-ship/ship`. Write the name in lowercase, with hyphens between words, and use it once on the page. You can't use `actions`, because the header actions have that address.

Halogen checks that the user may open the page before the handler runs. If the input isn't valid, it answers with a `422`. A handler may also have an `authorize` method, for users who may open the page but not run this handler.
:::

:::go
Its `Handle` method receives the user and the input, and what it returns goes back to the component as JSON. You add it to the page with `Handler`.

The handler's name is part of its address, so this one is at `/admin/scan-to-ship/ship`. Write the name in lowercase, with hyphens between words, and use it once on the page. You can't use `actions`, because the header actions have that address.

Halogen checks that the user may open the page before the handler runs. If the input isn't valid, it answers with a `422`. A handler may also have an `Authorize(ctx context.Context, user *models.User) error` method, for users who may open the page but not run this handler.
:::

:::php
It is a controller with an `__invoke` method, so it receives the request and returns a response like any other in your application. You add it to the page in `handlers`, under the name it has in the address.

This one is at `/admin/scan-to-ship/ship`. Write the name in lowercase, with hyphens between words. You can't use `actions`, because the header actions have that address.

Halogen checks that the user may open the page before the handler runs. Validate the input yourself, as this one does. If the input isn't valid, Laravel answers with a `422`.
:::

:::warning
Halogen doesn't know which record your handler changes. Find the record within the user's scope and check the policy before you write, as this example does.
:::

Send the handler's address to the component as part of its data. You get it from :rust[the handler's `url`]:go[`halogen.HandlerURL`]:php[the page's `handlerUrl` method].

### Reading the address

You may read values from the query string, such as a period to report on. :rust[Declare them as a type:]:go[Declare them as a type:]:php[Your `props` method receives the request, so read them there. Keep the values within limits, since anyone can edit an address:]

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/scan-query]{meta='title="src/admin/pages/scan_to_ship.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/query/scan_to_ship.go#panels/pages/scan-query]{meta='title="admin/scan_to_ship.go"'}

:::rust
Then receive it in `props`. Keep the values within limits, since anyone can edit an address:
:::

:::go
Then receive it in `Props`. Keep the values within limits, since anyone can edit an address:
:::

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/custom-pages-2]{meta='title="src/admin/pages/scan_to_ship.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/query/scan_to_ship.go#panels/pages/custom-pages-2]{meta='title="admin/scan_to_ship.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Query/ScanToShipPage.php#panels/pages/custom-pages-2]{meta='title="app/Admin/Pages/ScanToShipPage.php"'}

:::rust
Your `props` don't receive the request itself. If they need something else from it, such as a value in the session, write a type that implements `PageQuery`. In this example, each packing table keeps its country in the session:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/page-query]{meta='title="src/admin/pages/scan_to_ship.rs"'}

Set `type Query = PackingTable` on the page, and `props` receives it in place of the query string. Halogen calls `read` on each visit, and again when the component reloads its data.
:::

:::go
The `ctx` of `Props` is the one of the request. To use a value from the session, [add it to the context](index.md#keeping-a-value-for-the-whole-request) in a middleware.
:::

### Opening one page for each value [#a-value-in-the-address]

A page may show one thing at a time, such as the sales of one year. Put the value's name in the page's :rust[`SLUG`]:go[`Slug`]:php[`slug`] in braces, and read it using :rust[`custom::param`]:go[`halogen.PathValue`]:php[`$request->route`]:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/custom-pages/value]{meta='title="src/admin/pages/sales_year.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/value/sales_year.go#panels/custom-pages/value]{meta='title="admin/sales_year.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Value/SalesYearPage.php#panels/custom-pages/value]{meta='title="app/Admin/Pages/SalesYearPage.php"'}

A value of another type, such as `sales/soon`, answers `404`.:php[ The pattern in `where` sees to that.] Anyone can edit an address, so check the value as this page does.

:::rust
If the value names a record, find it in `authorize` and ask its policy there.
:::

:::go
If the value names a record, find it in `Authorize` and ask its policy there.
:::

:::php
If the value names a record, return that record from `abilityRecord`. Halogen asks its policy for the page's `ability`.
:::

The page has no sidebar item, since an item can't know which year to open. If another page's address is the part before the value, such as `sales`, that page's item stays selected and the breadcrumbs lead back to it.

To link to the page, pass the value to :rust[`url_to`]:go[`PageURL`]:php[`url`]:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/custom-pages/value-link]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/value/sales_year.go#panels/custom-pages/value-link]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/Value/SalesDashboard.php#panels/custom-pages/value-link]{meta='title="app/Admin/Dashboards/SalesDashboard.php"'}

An address starts with a fixed word, and each value fills one whole part of it. The panel doesn't start if a page breaks this, or if two pages would answer one address. A fixed address wins over a value, so `sales/export` may have a page of its own. For a page below a resource's address, such as `orders/{id}/packing`, write a [page of a record](../resources/record-pages.md) instead.

:::go
The actions in the header of such a page can't run on the queue or take files.
:::

### Writing the component [#draw-a-custom-page]

Register the component under the name that the page gives. Don't start the name with `Halogen/`, which is for Halogen's own pages. You write this in the [frontend module](../customization/custom-components.md) of your application:

::include[../../packages/{renderer}/samples/panels/custom-pages/halogen-extensions.{ext}]{meta='title="resources/js/halogen-extensions.{ext}"'}

The panel also has to know which file holds the component. Name it once, using the :rust[`pages`]:go[`Pages`]:php[`pages`] method of an asset module:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/asset-module]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/admin/panel.go#panels/pages/asset-module]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/CustomPages/AdminPanelProvider.php#panels/pages/asset-module]{meta='title="app/Providers/AdminPanelProvider.php"'}

If no asset module names the component, :rust[the application doesn't start]:go[the application doesn't start]:php[the panel shows an error while `APP_DEBUG` is on].

The component finds your data under `props`, whose type comes from [the JSON Schema beside it](../customization/custom-components.md#draw). This one sends each number that the scanner reads to `props.shipUrl`, and lists the orders that were shipped:

::include[../../packages/{renderer}/samples/panels/custom-pages/halogen/pages/scan-to-ship.{ext}]{meta='title="resources/js/halogen/pages/scan-to-ship.{ext}"'}

`requestJson` sends the session and the CSRF token with your data, and returns the answer of your handler. `toast` shows a message in the corner of the panel. `router.reload` then asks the server for the page's data again, so the list has the order that just shipped.

If the server refuses the request, `requestJson` throws an error. `errorMessage` reads the server's words from it, such as "No order #1042.", and `endSession` asks the user to log in again. [Sending requests](../shared/javascript-packages.md#sending-requests) shows the other functions, such as the one that reads the message of each field.

Then build the module:

```bash
npm run build:halogen
```

The panel shows the sidebar, the title and the header actions around your component. To change this frame, you may give the page a `layout` function. It receives the props of the page and returns the title. It may also return the breadcrumbs, the heading, the description, or buttons that go before the server's actions.

Each framework has its own place for the function:

- In React, it is a property of the component.
- In Vue, you set it with `defineOptions`.
- In Svelte, you export it from the `<script module>` block.
- A custom element sends a `halogen-layout` event instead, to change its breadcrumbs.

## Opening a page of plain HTML [#own-html]

You may already have a page that needs nothing of the panel, such as a board for the screen in the warehouse. To show it inside the panel, write a [custom element](../customization/custom-elements.md), which needs no build. To keep it as it is, serve it from a route of your application:

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/own-html]{meta='title="src/packing_board.rs"'}

::include[../../go/examples/shop/docs/panels/pages/own-html/handlers/packing_board.go#panels/pages/own-html]{meta='title="handlers/packing_board.go"'}

::include[../../php/examples/shop/docs/routes/web.php#panels/pages/own-html]{meta='title="routes/web.php"'}

Your panel shares its users and sessions with your application, so someone who logged in to the panel opens this page without another login. The route asks for a login and then for the rule that opens the panel.

Keep the address outside the panel's path, as in `/packing-board` and not `/admin/packing-board`. Unless a link opens in a new tab, the panel opens an address below its path as one of its own pages. Then [add a link](navigation.md#adding-your-own-links) to the sidebar.

:::rust
Add the routes to the web routes of your application. A guest goes to your application's login page. If only the panel has one, they get a `401` response.
:::

:::go
Pass the function to `Web` in your application's `Routes`. The [session middleware](https://laravel.com/go/docs/0.x/authentication#the-session-middleware) has to run on those routes, as in every new application. A guest goes to the route named `login`. If only the panel has a login page, they get a `401` response.
:::

::::php
A guest goes to the route named `login`. If only the panel has a login page, send them there in `bootstrap/app.php`, where `admin` is the ID of your panel:

::include[../../php/examples/shop/docs/app/CustomPages/GuestsToPanel.php#panels/pages/own-html]{meta='title="bootstrap/app.php"'}
::::

:::warning
This page has neither the panel's sidebar nor its [content security policy](../production/security.md#csp). A [second factor](../users/multi-factor-authentication.md) that the panel requires, a [verified email address](../users/registration.md#email-verification) and the [limit on idle users](../users/login.md#idle-timeout) don't protect it either.
:::

If the page needs them, add its route to [the panel's own routes](index.md#adding-your-own-routes) instead. Then its address is below the panel's path, so open its link with :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`]. The panel's policy applies to this page too, so an inline script or a `<style>` element needs [the nonce](../production/security.md#adding-a-script-or-style-of-your-own).

A page of your own may also send its content bit by bit, for a long report for example. Laravel calls this a :rust[[streamed response](https://laravel.com/rust/docs/0.x/responses#streamed-responses)]:go[[streamed response](https://laravel.com/go/docs/0.x/responses#streamed-responses)]:php[[streamed response](https://laravel.com/docs/responses#streamed-responses)].

## Available methods

These belong to a page made of fields, tables and widgets:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Page | `#[halogen::page]`, `policy` | `NewPage`, `AccessAbility` | `FormPage`, `Page`, `ability`, `abilityModel` | Declare the page and who may open it. |
| Form | `components` | `Form` | `form` | List the fields. |
| Loading | `mount` | `MountFunc` | `mount` | Return the values to start with. |
| Saving | `submit`, `authorize_submit` | `SubmitFunc`, `SubmitFor` | `submit`, `submitAbility` | Save the values, and decide who may. |
| After a save | `redirect` | `RedirectFunc` | `redirectUrl` | Lead to another page. |
| Conflicts | `version` | `VersionFunc` | `version` | Notice a save by someone else. |
| Store | `store` | `Store` | a class in the page's constructor | Load, check and save in one place. |
| Table | `table`, `PageTable::resource`, `PageTable::source` | `Table`, or a table widget in `FooterWidgets` | `table`, or a table widget in `footerWidgets` | Show rows below the form. |
| Widgets | `header_widgets`, `footer_widgets` | `HeaderWidgets`, `FooterWidgets` | `headerWidgets`, `footerWidgets` | Show widgets around the content. |
| Actions | `header_actions` | `HeaderActions` | `headerActions` | Add buttons beside the title. |
| Texts | `heading`, `subheading`, `submit_label` | `HeadingFunc`, `Subheading`, `SubheadingFunc`, `SubmitLabel`, `SubmitLabelFunc` | `title`, `subheading`, `submitLabel` | Change the title, the line below it and the button. |
| Address | `slug`, `title`, `cluster` | `Slug`, `Cluster` | `#[Slug]`, `slug`, `title`, `cluster` | Set the path and the name. |
| Item | `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation_badge`, `navigation_parent_item`, `navigation_active_icon`, `navigation = false` | `NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort`, `NavigationBadgeFunc`, `NavigationParentItem`, `NavigationActiveIcon`, `WithoutNavigation`, `Placement` | `#[Navigation]`, `navigationLabel`, `navigationIcon`, `navigationGroup`, `navigationSort`, `navigationBadge`, `navigationParentItem`, `navigationActiveIcon`, `hasNavigation` | Arrange the [sidebar item](navigation.md). |
| Width | `max_content_width` | `MaxContentWidth` | `maxContentWidth` | Limit the width of the content. |
| Activity log | `without_activity_log` | `WithoutActivityLog` | `hasActivityLog` | Leave the page out. |
| Subscription | `requires_tenant_subscription` | `RequiresTenantSubscription`, `WithoutTenantSubscription` | `requiresTenantSubscription` | Require one, or make an exception. |
| Discussion | `discussions`, `moderate_discussion` | `Discussions`, `ModerateDiscussionFor` | `hasDiscussions`, `moderateDiscussionAbility` | Let users [discuss the page](collaboration.md#discussions). |
| Links | `url`, `url_in` | `URL`, `URLIn` | `url` | Link to the page. |

These belong to a page you draw yourself:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Component | `COMPONENT` | `Component` | `component` | Name the component to draw. |
| Access | `authorize` | `Authorize` | `ability`, `abilityModel` | Decide who may open the page. |
| Data | `props`, `Query` | `Props` | `props` | Return the component's data. |
| Value in the address | `param`, `url_to`, `url_to_in` | `PathValue`, `PageURL`, `PageURLIn` | `where`, `abilityRecord`, `url` | Read [a value](#a-value-in-the-address) and link to it. |
| Handlers | `handlers`, `add`, `handle` | `Handler`, `Handle` | `handlers` | Answer the component's requests. |
| Handler links | `url`, `url_in` | `HandlerURL` | `handlerUrl` | Return a handler's address. |
| Header and width | `header_actions`, `MAX_CONTENT_WIDTH` | `HeaderActions`, `MaxContentWidth` | `headerActions`, `maxContentWidth` | Add buttons beside the title and limit the width. |
| Subscription | `REQUIRES_TENANT_SUBSCRIPTION` | `RequiresTenantSubscription`, `WithoutTenantSubscription` | `requiresTenantSubscription` | Require one, or make an exception. |
| Asset module | `pages` | `Pages` | `pages` | Name the components that a file holds. |
