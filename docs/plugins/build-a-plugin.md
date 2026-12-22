---
title: Building a Plugin
description: Build Stock alerts with a sidebar notice, an authorized download and a reorder point stored beside each product.
type: how-to
api:
  rust: halogen::Plugin
  go: halogenhq.dev/halogen.Plugin
related:
  - extending/plugins
  - extending/publish-a-plugin
  - extending/render-hooks
  - extending/custom-components
  - extending/asset-modules
---

:::rust
Shop's `StockAlerts` implements `Plugin<User>` to warn admins about low stock and offer a CSV download.
:::

:::go
Shop's `StockAlerts` implements `halogen.Plugin[models.User]` to warn admins about low stock and offer a CSV download.
:::

```shell
laravel make:halogen-plugin StockAlerts --element
```

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/plugins/stock_alerts.go#extending/build-a-plugin/2]{meta='title="admin/plugins/stock_alerts.go"'}

## Add the count and download

:::rust
Replace the generated registration in `src/admin/plugins/stock_alerts.rs`. Give the notice its count, threshold and URL. Check `ProductPolicy::create` before computing the count and again in the authenticated handler. A user can request the CSV directly.

Keep the element and stylesheet in the embedded `dist/`. Read the deployment threshold from the config section and fail startup if it's below one.
:::

:::go
In `admin/plugins/stock_alerts.go`, read the deployment threshold in `Install`. Refuse a value below one and store it as a service. Have `Register` add the hook, the authenticated route and the embedded module.

Check `policies.CreateProduct` both in `VisibleFor` and in the download handler. A user can request the CSV directly. This example includes the reorder point query below, so apply the migration before opening the panel.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/3]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/3]{meta='title="admin/plugins/stock_alerts.go"'}

:::rust
Edit the generated registration to place the notice with `plugin_with`. Keep one registration per panel.
:::

:::go
Construct a separate value for each panel and pass it to `Plugins`.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/admin/panel.go#extending/build-a-plugin/4]{meta='title="admin/panel.go"'}

## Keep a product's reorder point [#keep-a-products-reorder-point]

:::rust
Key the plugin's table by product. Implement [a related value](custom-components.md#keep-a-related-value-in-your-own-tables) to load the points together and write each change in the product's transaction.
:::

:::go
Key the plugin's table by product. Use a `db:"-"` field on `Product` and implement [a related value](custom-components.md#keep-a-related-value-in-your-own-tables). Load the points in record order and save through the request context.
:::

::include[../../rust/examples/shop/database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs#extending/build-a-plugin/reorder-points-table]{meta='title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs"'}

::include[../../go/examples/shop/database/migrations/stock_alert_reorder_points.go#extending/build-a-plugin/reorder-points-table]{meta='title="database/migrations/stock_alert_reorder_points.go"'}

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-points]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/reorder_points.go#extending/build-a-plugin/reorder-points]{meta='title="admin/plugins/reorder_points.go"'}

:::rust
Use the product's threshold for the count and download, falling back to the deployment setting. Add `StockAlertsReorderPoint` beside `StockAlertsNotice` in the module's `components` list.
:::

:::go
Use the same `lowOnStock` query for the hook and download. Fall back to the deployment setting when the product has no point. Include the field in the plugin's component list.
:::

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-low-on-stock]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/reorder-low-on-stock]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../rust/examples/shop/src/admin/resources/products.rs#extending/build-a-plugin/reorder-point-field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#extending/build-a-plugin/reorder-point-field]{meta='title="admin/products.go"'}

## Registration points [#registration]

:::rust
Use the panel's setters in `Plugin::register`. Keep it free of side effects. Laravel also needs a pass with default configuration to discover providers.
:::

:::go
Call the panel's setters in `Register`. `Plugins` calls it immediately, in list order. Implement `PluginInstaller` to add services once and `PluginSettings` to validate each value.
:::

| Option | Rust | Go | Does |
|---|---|---|---|
| Identity | `ID`, `SCHEMA` | `ID`, `Schema` | Names the plugin and wire version. Use a unique kebab-case ID. |
| Release | `VERSION`, `MANIFEST_DIR` | Module metadata | Identifies the release. Rust also locates props schemas here. |
| Installation | `Config`, `providers` | `Install` | Supplies settings, services, migrations and listeners. |
| Content | `resource`, `page`, `custom_page`, `render_hook` | `Resources`, `Pages`, `CustomPages`, `RenderHooks` | Adds screens and components. |
| Assets | `asset_module`, `stylesheet` | `AssetModules`, `Stylesheet` | Registers browser files. |
| Navigation | `navigation_group`, `navigation_groups`, `navigation_item` | `NavigationGroups`, `NavigationItems` | Adds groups and links. |
| Access | `authorize_with`, `multi_factor_authentication_provider`, `content_security_policy` | `AuthorizeFunc`, `MultiFactorAuthenticationProvider`, `ContentSecurityPolicy` | Adds grant checks, second factors and allowed sources. |
| Translations | `catalog`, `catalog_translations` | `Catalog`, `CatalogTranslations` | Registers messages and panel overrides. |
| Lists | `resources_with`, `add_column`, `add_filter` | `ResourcesFunc`, `AddColumn`, `AddFilter` | Adds columns and filters across resources. |
| Actions | `add_header_action`, `add_record_action`, `add_record_header_action`, `add_bulk_action` | `AddHeaderAction`, `AddRecordAction`, `AddRecordHeaderAction`, `AddBulkAction` | Adds actions at each supported level. |
| Dashboard | `widget`, `widget_with`, `without` | `Widgets`, `WithoutPanelWidgets` | Adds home widgets or omits them from one dashboard. |
| Routes | `routes`, `authenticated_routes` | `Routes`, `AuthenticatedRoutes` | Registers public or member routes under the panel path. |
| Startup | `boot`, `on_boot` | `CheckSettings`, `Boot`, `OnBoot` | Checks settings and runs startup callbacks. |

### Placement

:::rust
Store `Placement` on the plugin. A `cluster` takes precedence over `navigation_group`. Use `configured_resource` with `with_configuration`, or `placement` through `page_with` or `custom_page_with`. Give adjacent links the `sidebar_group`.
:::

:::go
Keep a `halogen.Placement` on the builder. `Cluster` takes precedence over `NavigationGroup`. Pass its address to each resource's or page's `Placement` and use `SidebarGroup` for adjacent links.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-1]{meta='title="src/admin/plugins/catalog_links.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/links/catalog_links.go#extending/build-a-plugin/reference-1]{meta='title="admin/plugins/catalog_links.go"'}

### Reading the plugin

:::rust
Read the serving panel's value with `halogen::plugin`. For request data, use `user_name`, `i18n::locale`, `tenancy::id` or `tenancy::key`. Query authorized records through `halogen::panel`.
:::

:::go
Read the serving panel's value with `halogen.PluginOf`. Get the user's display name from `halogen.UserNameOf`, the language from `i18n.Locale` and tenant identity from `tenancy.ID` or `tenancy.Key`.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-2]{meta='title="src/admin/plugins/catalog_links.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/reading/catalog_links.go#extending/build-a-plugin/reference-2]{meta='title="admin/plugins/catalog_links.go"'}

### Installation

:::rust
Use `Config = ()` without settings. Otherwise derive `Section` for deployment settings. A packaged plugin adds a service provider for discovery, even when a setting controls registration.
:::

:::go
Read deployment settings through `app.Env` in `Install`. Register shared services once, even when several panels use the plugin.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-4]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/settings/stock_alerts.go#extending/build-a-plugin/reference-4]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-5]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/banner/plugin.go#extending/build-a-plugin/reference-5]{meta='title="go/plugin.go"'}

### Settings with one owner

:::rust
A plugin may fill an unset panel option. If two owners set it, remove one declaration. Check branding (`colors`, `theme_color`, `without_theme_switcher`), `navigation_with`, `without_ui`, `locale_with`, `on_locale_changed`, `translation_driver`, `form_defaults`, `timebox`, `user_name_with` and `user_avatar_with`.

Register a [catalog](../panels/languages.md) with every English key. Other locales fall back to English. Use `Label::count` for quantities and `Label::with` for substitutions.
:::

:::go
A plugin may supply a missing panel option. Resolve conflicts by keeping one owner. Check `Colors`, `ThemeColor`, `WithoutThemeSwitcher`, `NavigationFunc`, `WithoutUI`, `LocaleFunc`, `OnLocaleChanged`, `TranslationDriver`, `FormDefaults`, `Timebox`, `UserNameFunc`, `UserAvatarFunc` and `WorkbookImports`.

Give `i18n.NewCatalog` every English key. Missing translations fall back to English. Use `LabelCount` for quantities and `LabelWith` for substitutions.
:::

### Settings that only the host sets

:::rust
Leave `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock`, `assistant` and `content_security_policy_report_only` to the host. Duplicate single settings such as `density` stop boot. Navigation and policy sources accumulate.
:::

:::go
Leave `GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock`, `Assistant` and `ContentSecurityPolicyReportOnly` to the host. Duplicate single settings such as `Density` stop registration. Navigation and policy sources accumulate.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-7]{meta='title="src/admin/plugins/supplier_catalog.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/supplier/supplier_catalog.go#extending/build-a-plugin/reference-7]{meta='title="admin/plugins/supplier_catalog.go"'}

### Dashboard widgets

:::rust
Add `OutOfStock` once. A dashboard with its own stock summary can exclude the plugin widget by type.
:::

:::go
Register the stock widget once. A dashboard with its own summary can exclude the plugin widget by name.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-9]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/widgets/stock_alerts.go#extending/build-a-plugin/reference-9]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-10]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/dashboard/dashboard.go#extending/build-a-plugin/reference-10]{meta='title="admin/dashboard.go"'}

### Boot

:::rust
Refuse a tenant panel if your query counts every store. Inspect `AnyPanel` through `id`, `path`, `domain`, `renderer`, `locale`, `locales`, `has_tenancy`, `tenant_model`, `resources`, `has_resource`, `plugin_ids` and `has_plugin`.
:::

:::go
Refuse a tenant panel if your query counts every store. Implement `PluginBooter` and inspect `PanelInfo` through `ID`, `Path`, `Domain`, `BrandName`, `Renderer`, `Locale`, `Locales`, `TenantModel`, `Resources`, `Plugins`, `HasTenancy`, `HasResource` and `HasPlugin`.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-12]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/boot/stock_alerts.go#extending/build-a-plugin/reference-12]{meta='title="admin/plugins/stock_alerts.go"'}

### Public routes

:::rust
Keep public responses independent of the signed-in user. For a reusable status link, make the implementation generic over `U` and `P: PanelId`.
:::

:::go
Keep public responses independent of the signed-in user. To reuse a status link, accept any `auth.Authenticatable`.
:::

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-14]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/routes/panel.go#extending/build-a-plugin/reference-14]{meta='title="admin/panel.go"'}

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-15]{meta='title="src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/statuslink/plugin.go#extending/build-a-plugin/reference-15]{meta='title="go/plugin.go"'}

### Write events

:::rust
Register `at_dispatch` listeners for work inside a write's transaction. Report plugin changes with `action::changed` and `ActionChange::new`. Use `without_database_transactions` for actions that call external services. Identify import workflows with `import::is_run` and leave retries to **Try again**.
:::

:::go
Register `laravel.ListenAtDispatch` listeners for transactional writes. Report plugin changes with `action.Changed` and `action.NewChange`. Use `WithoutDatabaseTransactions` for external calls. Identify import workflows with `imports.IsRun` and leave retries to **Try again**.
:::

## Check the download [#test-the-plugin]

:::rust
Check conformance with `assert_plugin_conforms`. Exercise the download on Shop's panel as a guest, a staff member and an admin.
:::

:::go
Check registration against the component schemas in `resources/js/halogen`. Request the CSV as a guest, a staff member and an admin.
:::

::include[../../rust/examples/shop/tests/stock_alerts_plugin.rs#extending/build-a-plugin/7]{meta='title="tests/stock_alerts_plugin.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts_test.go#extending/build-a-plugin/7]{meta='title="admin/plugins/stock_alerts_test.go"'}
