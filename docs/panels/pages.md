---
title: Schema pages and custom pages
description: Build a settings form from panel components or supply a browser component with typed data and authorized handlers.
type: how-to
related:
  - panels/navigation
  - resources/record-pages
  - extending/asset-modules
  - testing/pages-and-widgets
filament: Page
api:
  rust: halogen::Page
  go: halogenhq.dev/halogen.Page
---

Choose a schema page when fields, tables and widgets fit the task. Choose a custom page when you need a different interaction, such as scanning parcels.

## Schema pages

Generate a form with `laravel make:halogen-page Settings --form`. Use `--read-only` instead for a page that only displays values. Target another panel with :rust[`--panel Warehouse`]:go[`--dir warehouse`].

Shop lets the whole team read store settings. Only admins can save them.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/1]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/admin/settings.go#panels/pages/1]{meta='title="admin/settings.go"'}

:::rust
Put `#[halogen::page]` on the `Page` implementation and name its access policy. Register it with `page` or use `page_with` for panel-specific placement.
:::

:::go
Give `halogen.NewPage` the title and access ability. Configure the returned value for this panel and register it with `Pages`.
:::

| Option | Rust | Go | Does |
|---|---|---|---|
| Form | `components` | `Form` | Binds fields to the page's data. |
| Initial values | `mount` | `MountFunc` | Reads the data for this user. |
| Save | `submit` | `SubmitFunc` | Handles validated data. Omit for read-only pages. |
| Save access | `authorize_submit` | `SubmitFor` | Makes the form read-only on denial and rejects submission with `403`. |
| Concurrent saves | `version` | `VersionFunc` | Detects edits since the form loaded. |
| Storage | `store` | `Store` | Delegates loading, version checks and saving. |
| Rows | `table` | `Table` | Places a table below the form. |
| Commands | `header_actions` | `HeaderActions` | Adds independently authorized actions. |
| Summaries | `header_widgets`, `footer_widgets` | `HeaderWidgets`, `FooterWidgets` | Places widgets around the form. |
| Heading | `heading`, `subheading` | `HeadingFunc`, `Subheading`, `SubheadingFunc` | Describes the loaded data. |
| Button | `submit_label` | `SubmitLabel`, `SubmitLabelFunc` | Names the save operation. |
| History | `without_activity_log` | `WithoutActivityLog` | Excludes the page from the activity log. |
| Subscription | `requires_tenant_subscription` | `RequiresTenantSubscription` | Requires a tenant subscription. |

Without a mount step, fields start from their defaults. Without a separate submit check, anyone who can open a writable page can submit it.

:::go
Use `RedirectFunc` for a destination that depends on the submitted values. Use `WithoutTenantSubscription` to exempt this page from a panel subscription requirement.
:::

Set the slug, [navigation](navigation.md) and [content width](branding.md#layout) for each destination. Enable panel [transactions](configuration.md) to include writes in the same transaction.

### Detect conflicting edits

Return a version that changes with each save. Reserve `version` for the form's token. A versioned save checks again inside a transaction. Lock the row there so another writer waits. A mismatch leaves the database untouched and lets the user [resolve conflicting fields](../rust/resources/stale-saves.md).

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/settings-version]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/version.go#panels/pages/settings-version]{meta='title="admin/settings.go"'}

### Read and save through a store

Keep the gateway key encrypted in storage. Leave the password control blank to retain the current value.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/gateway-key-column]{meta='title="src/models/setting.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/models/setting.go#panels/pages/gateway-key-column]{meta='title="models/setting.go"'}

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/settings-store]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/store/settings.go#panels/pages/settings-store]{meta='title="admin/settings.go"'}

Read the key as a :rust[`Secret`]:go[`form.Secret`] and call :rust[`expose`]:go[`Expose`] only at the write. Let the store supply mount, version and save together. The page still controls permissions, validation and presentation.

### Choose related records and check unique values

A page has no resource model to infer the target column. Use :rust[`unique_in` or `unique_in_where`]:go[`UniqueIn` or `UniqueInWhere`] and name the relationship's display column.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/2]{meta='title="src/admin/pages/receive_stock.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/receive_stock.go#panels/pages/2]{meta='title="admin/receive_stock.go"'}

Register the related resource. Page selects support search. Keep :rust[`create_option_form`, `edit_option_form` and `table_select`]:go[`CreateOptionForm`, `EditOptionForm` and `TableSelect`] on resource forms.

### Add a list and commands

Reuse a resource table to show products that need restocking. Choose :rust[`columns`, `query_with`, `default_sort` and `record_actions`]:go[`Columns`, `QueryFunc`, `DefaultSort` and `RecordActions`] on the table widget.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/4]{meta='title="src/admin/pages/low_stock.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/low_stock.go#panels/pages/4]{meta='title="admin/low_stock.go"'}

Authorize a cache reset separately from saving settings.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/6]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/settings.go#panels/pages/6]{meta='title="admin/settings.go"'}

Adapt the heading and button to the current user and values.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/7]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/panels/pages/schema-pages/admin/wording.go#panels/pages/7]{meta='title="admin/settings.go"'}

## Custom pages

Generate the station with `laravel make:halogen-page ScanToShip --custom`. Add `--element` for a custom element.

:::rust
Implement `PanelPage` and `CustomPage`. Register with `custom_page` or `custom_page_with`. Add typed handlers through `handlers`.
:::

:::go
Implement `CustomPageDefinition`. Attach each `Handler` to `NewCustomPage` and register the result with `CustomPages`.
:::

Build `shipUrl` with :rust[`ShipScanned::url`]:go[`halogen.HandlerURL`]. Check page access before computing props. For every scan, validate the number, find the order within the user's scope and check shipping access before updating it.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/custom-pages-1]{meta='title="src/admin/pages/scan_to_ship.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/admin/scan_to_ship.go#panels/pages/custom-pages-1]{meta='title="admin/scan_to_ship.go"'}

To let packers choose the reporting period, declare a query type. Clamp the range to 1 through 72 hours. This version returns order numbers only.

::include[../../rust/examples/shop/docs/panels/src/pages.rs#panels/pages/custom-pages-2]{meta='title="src/admin/pages/scan_to_ship.rs"'}

::include[../../go/examples/shop/docs/panels/pages/custom-pages/query/scan_to_ship.go#panels/pages/custom-pages-2]{meta='title="admin/scan_to_ship.go"'}

## Draw a custom page

List `ScanToShip` in the [asset module](../rust/extending/asset-modules.md) manifest. Register that name once, outside the reserved `Halogen/` namespace.

```ts
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./pages/scan-to-ship'));
```

Read application data under `props`. For the scanner page, display the shipped orders and post scans to `props.shipUrl`.

```tsx
import type { CustomPage } from '@halogenhq/react';
import type { ScanToShipProps } from '../scan-to-ship.schema';

const ScanToShip: CustomPage<ScanToShipProps> = ({ props }) => (
    <ul>{props.shipped.map(order => <li key={order.number}>{order.number}</li>)}</ul>
);

ScanToShip.layout = ({ title, maxContentWidth }) => ({
    title, maxContentWidth, breadcrumbs: [{ title }],
});

export default ScanToShip;
```

Build the module with `npm run build:halogen`.

The shell uses the server's title and width by default. A `layout` callback can supply breadcrumbs, heading, description and actions. Authorized server actions follow those actions. A [custom element](../rust/extending/custom-elements.md) can send `halogen-layout` to update its trail.
