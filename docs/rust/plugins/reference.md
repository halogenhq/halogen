---
title: Plugin registration and lifecycle
description: The Plugin trait, its versions and value per panel, configuration, service providers, registration, the settings and widgets it adds, boot, routes and checks.
type: reference
related:
  - plugins/build
  - plugins/install
  - extending/asset-modules
  - testing/extensions
  - reference/boot-errors
prerequisites:
  - plugins
filament: Plugin
---

Implement [`Plugin<U, P>`](https://docs.rs/halogen/latest/halogen/trait.Plugin.html) to register features on each panel that uses the plugin, and to add the crate's service provider to the application once. [Build a plugin](build.md) combines these hooks in Shop's stock alerts.

## The trait

The plugin type must be `Send + Sync + 'static`. `U` identifies the user type and `P` the panel ID type. Omitting `P` selects `Admin`.

| Item | Type or purpose |
|---|---|
| [`ID`](#id) | `&'static str` unique on the panel |
| [`SCHEMA`](#schema) | `u32` identifying the supported schema |
| [`VERSION`](#version) | `Option<&'static str>` for the crate release, default `None` |
| [`MANIFEST_DIR`](#manifest-dir) | `Option<&'static str>` for the crate directory, default `None` |
| [`Config`](#config) | Section implementing `Default + Send + Sync + 'static` |
| [`providers`](#installation) | `fn(&self, &mut Providers)` adds the crate's service providers. |
| [`register`](#register) | `fn(&self, Panel<U, P>, &Self::Config) -> Panel<U, P>` builds the panel. |
| [`boot`](#boot) | `async fn(&self, &AnyPanel<U>, &Self::Config) -> laravel::Result<()>` checks the finished panel. |

Only `register` needs a method implementation. `CatalogLinks` uses it to add a **Storefront** link. `CatalogLinksConfig` supplies the URL. The plugin's `navigation_group` setter takes any label, as the panel's own setters do, and the `panel` function passes it `Department::Catalog`.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/1]{meta='title="src/admin/plugins/catalog_links.rs"'}

## Identity [#id]

Keep `ID` stable across releases and editions. A panel rejects a repeated plugin or two plugins with the same ID. Use the ID to namespace embedded assets and custom elements. For a published crate, [derive it from the crate name](publish.md#name-the-crate).

## Schema version [#schema]

Every plugin declares `SCHEMA`, including one with no browser code. For prebuilt assets, use the literal version those files implement. Set the same value with `AssetModule::schema` on every module. The boot check rejects a missing module version or a mismatch between Halogen, the plugin and its modules.

## Crate version [#version]

Set `VERSION` to `Some(env!("CARGO_PKG_VERSION"))` in a published plugin. `halogen:doctor` reports it beside the ID and schema version. Application plugins can leave `None`. Compatibility checks use `SCHEMA` independently of the crate release.

## Crate directory [#manifest-dir]

`make:halogen-plugin --crate` sets `MANIFEST_DIR` to `Some(env!("CARGO_MANIFEST_DIR"))`. Conformance tests look there for `resources/js/halogen/<name>.schema.json`. With `None` they look in the crate running the tests.

## The plugin's value [#value]

`Panel::plugin_with` takes a value built with the plugin's setters. `Panel::plugin::<P>()` uses `P::default()`. Two panels can place the same link in different groups. Each panel passes its own value as `&self` to `register` and `boot`.

Pass those choices into registrations. `page_with` and `custom_page_with` can configure a page's group, slug, label and sort order. Use `configured_resource` to register a resource value. Keep environment settings in the [config section](#config).

### The plugin's place in the panel [#placement]

[`halogen::Placement`](https://docs.rs/halogen/latest/halogen/struct.Placement.html) holds where the application files the plugin's resources and pages: one of its clusters with `cluster::<C>()`, or a sidebar group with `navigation_group(label)`. Keep one in the plugin's value, starting from the plugin's own group, and let the plugin's `cluster` and `navigation_group` setters replace it.

In `register`, a resource declared with `configuration = Placement` takes it through `configured_resource(Resource::with_configuration(placement.clone()))`, and a page through `page_with::<P>(|page| page.placement(&placement))`. In a cluster, their items go to the cluster's sub-navigation and take no group. A link that the plugin adds to the sidebar beside them takes `placement.sidebar_group()`: the cluster's own group in a cluster, or else the placement's.

## Reading the plugin [#reading-the-plugin]

In a handler, page, render hook or job, `halogen::plugin::<P>().await?` returns an `Arc<P>` for the serving panel. Outside a panel request it selects the first panel that booted with the plugin.

This variation of `CatalogLinks` registers an authenticated route. Its `group` handler returns the configured group's label in the request's language, or an empty string when the value has no group.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/2]{meta='title="src/admin/plugins/catalog_links.rs"'}

The lookup fails if the request's panel lacks the plugin. Outside a panel request it fails if no panel has it.

```text
the panel `halogen::Admin@app::models::User` has no plugin `CatalogLinks`
```

`halogen::user_name(&user).await?` names a user as the same panel's user menu does: what the application gives [`user_name_with`](../panels/configuration.md#navigation-and-appearance), or else the user's `name` attribute, their login or their key. Store it with what the user did, such as who started a backup, since the plugin can't read the application's model.

## Configuration [#config]

Derive `laravel::config::Section` for deployment settings. `StockAlertsConfig` reads an integer from `STOCK_ALERTS_THRESHOLD` and defaults to ten units.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/4]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`register` and `boot` receive a reference to the section. A handler extracts `Section<StockAlertsConfig>`. Use `()` for a plugin without deployment settings.

The application discovers its own sections. A plugin crate discovers its sections in its [service provider](#installation). Startup requires the section to be set. The standalone conformance check uses its default.

## Installation [#installation]

A plugin crate ships a `ServiceProvider`, as every [Laravel for Rust package](https://laravel.com/rust/docs/0.x/packages) does, and `providers` adds it to the application. The host lists its panels alone.

`MaintenanceBannerServiceProvider` discovers `MaintenanceBannerConfig` in `config`, before the application's config files. In `register` it adds the crate's migrations and discovers its other services. `MaintenanceBanner` adds that provider, and its own `register` returns the panel unchanged.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/5]{meta='title="rust/src/lib.rs"'}

`app.discover` includes listeners and commands. Register individual listeners with `app.events().listen` or `listen_at_dispatch`. The application's `migrate` command runs migrations in filename order.

Laravel registers a provider type once. When two panels add the plugin, the value from the first panel supplies the provider, so a field that the provider reads from the plugin is the first panel's. A provider that the application lists in `src/app.rs` takes the place of the plugin's.

A plugin can add another in `register`, and the panel adds that plugin's providers too. The providers are known before any configuration is read, so this step calls `register` with the section's default. A plugin that `register` adds under a setting needs its provider added in `providers`, whatever the setting says.

```text
the panel at `/admin` can't boot:
- the plugin `links` is added under a setting, which is read after the service providers are known, so its `LinksServiceProvider` isn't registered: add it in the `providers` of the plugin that adds `links`, whatever the setting says
```

The check reads the providers that plugins add. Keep the plugin's own in `providers` rather than in another provider's, which the check can't see.

## Registration [#register]

After the panel builder and final configuration, `register` runs in plugin order. A plugin added by another follows the one that added it. Return the panel with its resources, pages, navigation, hooks, widgets, routes and assets.

Keep `register` free of side effects, since the panel also runs it to collect the [service providers](#installation). The panel checks all contributions together. Errors identify the plugin responsible.

## The panel's settings [#settings]

Some setters combine contributions in order. Others let a single owner choose the value, and a few are the host's alone.

### Settings that add up

| Setter | How contributions combine |
|---|---|
| `navigation_group`, `navigation_groups` | Append groups. A group whose label has the same key, a catalog's key or the words themselves, keeps its position and existing settings. Later declarations fill gaps. |
| `multi_factor_authentication_provider` | Append a provider with a distinct ID. |
| `content_security_policy` | Allow more sources in a directive, beside those allowed before. |
| `widget`, `widget_with` | Add [home dashboard widgets](#widgets) after the dashboard's own. |
| `resources_with` | [Add actions and columns](../resources/list-page.md#add-actions-and-columns-to-every-resource) across lists, including resources from plugins. |
| `authorize_with` | Append an [authorization hook](../resources/authorization.md#answer-before-the-policies) that runs before the policy. |

`SupplierCatalog` adds the **Catalog** group and a link to the supplier. It also allows the supplier's product images through `Directive::ImgSrc`.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/7]{meta='title="src/admin/plugins/supplier_catalog.rs"'}

Shop already gives **Catalog** the `Store` icon, so the group keeps its icon and position. On a panel without that group, the plugin adds it with `Package`. The panel's policy keeps every source the panel allowed, since a setter can only add one.

Duplicate IDs among [second-factor providers](../users-and-access/mfa.md#add-a-provider-of-your-own) fail the boot check.

### Settings of one value

A panel can replace its own earlier setting. A plugin can supply a single value only when the panel and other plugins leave it unset. This applies to the following settings.

- Branding, logos, touch icon, manifest, colors, theme, theme mode and switcher, theme color, fonts and density
- Content widths, form defaults, navigation builder, toast and bell positions
- Path, domain, renderer, locale, time zone and tenancy
- Where the [Content Security Policy](../deployment/csp.md#collect-violation-reports) reports go
- Login, registration and password reset pages and slugs, profile and the full multi-factor authentication configuration
- Files disk, upload limits and login limits

If a panel and plugin both set `colors`, the report names both owners.

```text
the panel at `/admin` can't boot:
- the `midnight-theme` plugin: it sets `colors`, which the panel sets as well: keep one, by dropping the panel's or by configuring the plugin without its own
```

Remove the panel's color declaration to accept the plugin's colors, or use the plugin's options to leave color selection to the panel.

### Settings that only the host sets

A plugin runs its `register` with the panel's own setters, and most of those that weaken security would go unnoticed by the host. The boot check refuses a plugin that calls one of these, whatever the host set:

| Setter | What it weakens |
|---|---|
| `guest_access` | Guests read the resources whose policies admit them |
| `allow_public_files_disk` | Uploads, exports and failed import rows may sit on a public disk |
| `without_history_encryption` | Pages stay readable in the browser's history after a logout |
| `without_session_lock` | Writes of one session can overwrite each other |
| `content_security_policy_report_only` | The browser reports a violation without blocking it |

```text
the panel at `/admin` can't boot:
- the `stock-alerts` plugin: it sets `guest_access`, which only the host may set, since it weakens the panel's security: drop it from the plugin, and let its docs ask the host to call `guest_access()` where the host wants it
```

If your plugin needs one, name it in the README, with what it gives up. The application then decides and makes the call on its own panel.

## Dashboard widgets [#widgets]

`Panel::widget::<W>()` appends a widget to the home dashboard. Use `widget_with` for options such as `eager` and `visible_for`. The widget has `Filters = ()` because it doesn't receive dashboard filters.

This `StockAlerts` variant registers `OutOfStock`. Its async `content` scopes the product query to the viewer and counts active products with zero stock. The result is a `StatsOverviewWidget` with one stat.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/9]{meta='title="src/admin/plugins/stock_alerts.rs"'}

A home dashboard that declares the same widget keeps it once in its own position. To exclude it, bring the plugin's `OutOfStock` type into scope in `src/admin/dashboard.rs`. This `ShopDashboard` loads the overview eagerly, adds two charts and excludes the plugin widget.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/10]{meta='title="src/admin/dashboard.rs"'}

A dashboard with a nonempty slug gets none of the panel's widgets. Without a home dashboard, those widgets appear nowhere. The panel rejects duplicate registrations, `on` placement on a resource page and name collisions between different widget types.

Only a home dashboard can use `without`, and only for a widget the panel adds.

```text
the panel at `/admin` can't boot:
- ShopDashboard leaves out the widget `out-of-stock`, which the panel doesn't add: drop the `without`
```

Custom widgets also need a component in the plugin's loaded manifest. See [Build a dashboard](../widgets/dashboards.md) for grid placement.

## Startup hook [#boot]

After the panel passes its boot check, `boot` sees the complete panel and resolved configuration. Use the [`StockAlertsConfig` section](#config) with this version of `StockAlerts`. It rejects tenant panels because its query counts the entire catalog. It also rejects thresholds under one.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/12]{meta='title="src/admin/plugins/stock_alerts.rs"'}

Returning an error stops startup. The panel's `on_boot` callbacks follow plugin boots and receive the same `AnyPanel`. Load data specific to a user or request during that request.

| Getter | Result |
|---|---|
| `id` | Panel ID such as `admin` |
| `path` | Mounted path such as `/admin` |
| `domain` | Optional host restriction |
| `renderer` | Optional renderer ID |
| `locale`, `locales` | Default locale and locales with messages |
| `has_tenancy`, `tenant_model` | Tenancy status and tenant model's `TypeId` |
| `resources`, `has_resource::<R>()` | All registered resources and a check for a specific type |
| `plugin_ids`, `has_plugin::<P>()` | Registered plugin IDs and a check for a specific plugin |

## Adding a plugin

Set a custom ID immediately after `Panel::new`. Registration binds plugins to the panel ID in effect at that point. Changing it afterward fails the boot check.

```text
`.id::<Write>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

## Routes

`Panel::routes` accepts guests and signed-in users. `authenticated_routes` requires panel admission. Both use the panel's session, locale, CSRF, Inertia and content security middleware.

This `panel` function registers `GET /stock-alerts/status` relative to the panel path. The async handler returns `ok`. Keep your renderer selection on the panel when adding these routes.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/14]{meta='title="src/admin/mod.rs"'}

Fixed routes take precedence over resource slugs. Handlers must authorize their own operations. These routes sit outside the tenant group. Use a tenant page for tenant-owned data.

## Asset modules

Add the plugin's own modules through `asset_module` in `register`. The panel selects modules for its renderer, falling back to custom elements only if the plugin has no module for that renderer.

A React component and custom element can therefore share a name across targets. Two loaded modules claiming that name fail the boot check. See [Targets](../extending/asset-modules.md#targets).

## Stylesheets

`AssetModule::stylesheets` links CSS for loaded modules after the base stylesheet. `Panel::stylesheet` links the panel's additional files last. Each URL appears once.

Halogen checks and versions local files by content. External URLs need an allowed `style-src` origin, which the plugin adds with `content_security_policy(Directive::StyleSrc, [..])`. For utilities that use the panel's tokens, [compile the plugin stylesheet](../extending/asset-modules.md#styling-a-plugin) with `@halogenhq/core/plugin.css`.

## A plugin of any panel

Use `U: PanelUser` and `P: PanelId` when the plugin needs no application-specific abilities. `StatusLink` registers a navigation item that opens the shop's status site in a separate tab.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/15]{meta='title="src/lib.rs"'}

For a plugin restricted to one user and panel ID, implement `Plugin<User, Write>` and select `Write` before registration.

## Tenants

Each plugin resource in a tenant panel must declare ownership or explicit sharing. Otherwise the panel reports the missing choice.

```text
the `low-stock` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

Plugin routes alone don't establish tenant context. Check `AnyPanel::has_tenancy` in `boot` if the feature can't operate under tenancy.

## Write events

Register listeners for [write events](../concepts/writes.md) in the crate's service provider. A listener marked `at_dispatch` runs inside the write transaction. Its writes commit or roll back with the record.

Read the request tenant with `halogen::tenancy::key`. Match the event's `resource` against the resource slug to follow a particular application resource.

## Actions that call a service

A panel may run every action in a transaction, and a plugin can't tell which application does. An action that calls a service, such as a backup's storage or a health check's probe, takes [`without_database_transactions`](../actions/write-an-action.md#call-a-service) in its definition. The transaction would hold a connection and its locks for the length of the call. A query from a thread or a task of the plugin's own can't join it, and fails. Test the action on a panel with `database_transactions()`, as well as on one without.

## A panel's imports among the runs [#import-runs]

A queued import runs as a workflow, among the application's own runs that `laravel::workflow::runs` lists. `halogen::import::is_run(&run.attributes)` tells an import's run by its labels. Its retry is the import's **Try again**, which checks whose import it is and that its [files are kept](../deployment/workers.md), so a plugin that lists the runs offers neither a retry nor a cancel of one.

## What the boot checks

| Problem | What the report identifies |
|---|---|
| Repeated plugin or ID | Plugin types and ID |
| Missing configuration | Plugin and section |
| A plugin added under a setting without its service provider | Plugin and provider |
| Incompatible schema | Plugin and expected and declared versions |
| Duplicate page or resource slug | Slug and owners |
| Conflicting single setting | Setting and both owners |
| Security setting that only the host sets | Plugin and setting |
| Repeated second factor | Provider ID |
| Duplicate, misplaced or conflicting widget | Widget name |
| Exclusion of an unregistered widget | Dashboard and widget |
| Missing component registration | Plugin, component and renderer |
| Duplicate component registration | Loaded modules and name |
| Invalid namespace or missing embedded file | Module and path |
| Missing tenant ownership | Resource and tenant model |
| Other failures in a plugin registration | Plugin and underlying error |

For a missing section, the report also explains how to discover it.

```text
- the `stock-alerts` plugin: its config section `StockAlertsConfig` isn't set: derive `laravel::config::Section` for it, and discover it in the `config` of the service provider that the plugin adds in `providers`
```

Correct the reported problems together. Plugin startup hooks run only after the panel passes. See [Boot checks](../reference/boot-errors.md) for the diagnostics.

## Testing

`assert_plugin_conforms::<User, R>(plugin)` takes the plugin's value, as `plugin_with` does, and checks it on an admin panel without tenants. It round-trips resource and hook schemas. With `contract-checks` it validates fixed props against component schemas under `MANIFEST_DIR`. `assert_plugin_conforms_in::<P, R, _, _>(panel)` checks the plugin as your own panel adds it, with the panel's ID, tenant and resources.

These checks skip the service providers, async `boot` and public files, and read the config section's defaults. Test the plugin with its deployment settings on your panel with `assert_panel_boots`. Check the home dashboard with `assert_widget_visible::<W>()`. Use `plugin_app` for feature tests in a standalone crate. See [Test server extensions](../testing/extensions.md).

## See also

- How-to: [Build a plugin](build.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- How-to: [Build a dashboard](../widgets/dashboards.md)
- Testing: [Test server extensions](../testing/extensions.md)
