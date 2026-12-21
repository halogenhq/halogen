---
title: Plugin registration and lifecycle
description: The Plugin trait, its versions and value per panel, what it reads, its configuration and providers, registration, settings, widgets, boot, routes and checks.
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

Implement [`Plugin<U, P>`](https://docs.rs/halogen/latest/halogen/trait.Plugin.html) to add features to each panel that lists the plugin, and to add the crate's service provider to the application once. [Build a plugin](build.md) puts these hooks together in Shop's stock alerts.

## The trait

The plugin type is `Send + Sync + 'static`. `U` is the panel's user type and `P` its panel ID type, `Admin` when you leave it out.

| Item | Type or purpose |
|---|---|
| [`ID`](#id) | `&'static str`, unique among the panel's plugins |
| [`SCHEMA`](#schema) | `u32`, the schema version that the plugin's assets implement |
| [`VERSION`](#version) | `Option<&'static str>`, the crate's release, `None` by default |
| [`MANIFEST_DIR`](#manifest-dir) | `Option<&'static str>`, the crate's directory, `None` by default |
| [`Config`](#config) | The config section, `Default + Send + Sync + 'static` |
| [`providers`](#installation) | `fn(&self, &mut Providers)`, which adds the crate's service providers. Nothing by default |
| [`register`](#register) | `fn(&self, Panel<U, P>, &Self::Config) -> Panel<U, P>`, which adds to the panel |
| [`boot`](#boot) | `async fn(&self, &AnyPanel<U>, &Self::Config) -> laravel::Result<()>`, which checks the finished panel. Nothing by default |

`ID`, `SCHEMA`, `Config` and `register` have no default. `CatalogLinks` adds a **Storefront** link, whose URL `CatalogLinksConfig` reads from `STOREFRONT_URL`. Its `navigation_group` setter takes any label, as the panel's own setters do, and the `panel` function passes it `Department::Catalog`.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/1]{meta='title="src/admin/plugins/catalog_links.rs"'}

## Identity [#id]

Keep `ID` the same across releases and in every language. A panel refuses a plugin that it lists twice, and two plugins of one ID. The ID also namespaces the plugin's embedded assets and custom elements. A published crate [derives it from the crate's name](publish.md#name-the-crate).

## Schema version [#schema]

Every plugin declares `SCHEMA`, one without browser code too. For prebuilt assets, give the literal version that those files implement, and the same number to each module with `AssetModule::schema`. The boot refuses a module without a version, and a version that differs between this Halogen, the plugin and its modules.

## Crate version [#version]

A published plugin sets `VERSION` to `Some(env!("CARGO_PKG_VERSION"))`, which `halogen:doctor` reports beside the ID and the schema version. A plugin of the application's crate leaves `None`. Nothing checks it: `SCHEMA` alone decides whether the plugin's assets match this Halogen.

## Crate directory [#manifest-dir]

`make:halogen-plugin --crate` sets `MANIFEST_DIR` to `Some(env!("CARGO_MANIFEST_DIR"))`. The conformance check reads `resources/js/halogen/<name>.schema.json` there, in an application's tests as in the crate's own. With `None`, it reads them in the crate that runs the tests.

## The plugin's value [#value]

`Panel::plugin_with` takes a value that the plugin's setters built, and `Panel::plugin::<P>()` takes `P::default()`. The value holds what the application decides in code, such as a sidebar group. Each panel passes its own value to `register` and `boot` as `&self`, so two panels can file the same link in different groups. What the deployment decides belongs to the [config section](#config).

Pass the application's choices on to what the plugin registers. `page_with` and `custom_page_with` set a page's slug, label, group and sort, and `configured_resource` registers a resource value.

### The plugin's place in the panel [#placement]

[`halogen::Placement`](https://docs.rs/halogen/latest/halogen/struct.Placement.html) holds where the application files the plugin's resources and pages: in one of its [clusters](../../panels/navigation.md#clusters) with `cluster::<C>()`, or under a sidebar group with `navigation_group(label)`. Keep one in the plugin's value, start it at the plugin's own group, and let the plugin's `cluster` and `navigation_group` setters pass the application's choice to it.

In `register`, a resource declared with `configuration = Placement`, over a model or a record store, takes it through `configured_resource(R::with_configuration(placement.clone()))`. A page takes it through `page_with::<P>(|page| page.placement(&placement))`, and a custom page through `custom_page_with` in the same way.

A cluster wins over a group. Its members go to the cluster's sub-navigation, under its path, and take no sidebar group. A link that the plugin adds to the sidebar beside them takes `placement.sidebar_group()`: the cluster's own group in a cluster, and the placement's group outside one.

## What a plugin reads [#reading-the-plugin]

A plugin knows neither the application's models nor its configuration. In a handler, a page, a render hook or a job, it reads what it needs of the serving panel:

| Call | Gives |
|---|---|
| `halogen::plugin::<P>().await?` | The `Arc<P>` that the panel of the request, or of the request that dispatched the job, lists. Elsewhere, the value of the first panel that booted with the plugin |
| `halogen::user_name(&user).await?` | The name that the panel's user menu shows: what [`user_name_with`](../../panels/configuration.md#navigation-and-appearance) gives, or else the user's `name` attribute, their login or their key |
| `halogen::i18n::locale()` | The request's locale, such as `vi`, in which the plugin's own values show, such as a tag's name. `en` outside a request |
| `halogen::tenancy::id()` | The request's tenant whatever its model, as `Publication:3`, the model's name and the key. `None` outside a tenant |
| `halogen::tenancy::key::<T>()` | The tenant's key, for a plugin that knows the tenant model `T`. An error outside a tenant |
| `halogen::panel::<U>().await?` | The panel, whose [`records`](../reference/server-api.md#modules-of-halogen) opens a resource's records for a user, through its policy, form and hooks |

Store the user's name with what they did, such as who started a backup. Keep the plugin's own rows apart by the tenant's identity, such as a type of tags for each tenant.

This variation of `CatalogLinks` registers an authenticated route. Its `group` handler returns the configured group's label in the request's language, or an empty string when the value has no group.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/2]{meta='title="src/admin/plugins/catalog_links.rs"'}

`halogen::plugin` fails when the request's panel lacks the plugin, or outside a request when every panel does:

```text
the panel `halogen::Admin@app::models::User` has no plugin `CatalogLinks`
```

## A panel's imports among the runs [#import-runs]

A queued import runs as a workflow, among the application's own runs that `laravel::workflow::runs` lists. `halogen::import::is_run(&run.attributes)` tells an import's run by its labels. Its retry is the import's **Try again**, which checks whose import it is and that its [files are kept](../deployment/workers.md#resume-a-stopped-import). A plugin that lists the runs offers neither a retry nor a cancel of one.

## Configuration [#config]

Derive `laravel::config::Section` for what the deployment sets. `StockAlertsConfig` reads an integer from `STOCK_ALERTS_THRESHOLD`, ten units by default.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/4]{meta='title="src/admin/plugins/stock_alerts.rs"'}

`register` and `boot` receive a reference to the section, and a handler extracts `Section<StockAlertsConfig>`. A plugin without deployment settings uses `()`, which needs no section.

The application discovers its own sections. A plugin crate discovers its sections in its [service provider](#installation). The boot refuses a plugin whose section isn't set, while the standalone conformance check reads its default.

## Installation [#installation]

A plugin crate ships a `ServiceProvider`, as every [Laravel Rust package](https://laravel.com/rust/docs/0.x/packages) does, and `providers` adds it to the application. The host lists its panels alone.

`MaintenanceBannerServiceProvider` discovers `MaintenanceBannerConfig` in `config`, before the application's config files. Its `register` adds the crate's migrations and discovers its other services. `MaintenanceBanner` adds that provider, and its own `register` returns the panel as it is.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/5]{meta='title="rust/src/lib.rs"'}

`app.discover` finds the crate's listeners and commands. `app.events().listen` and `listen_at_dispatch` register one listener each. The application's `migrate` runs the plugin's migrations among its own, in the order of their names.

Laravel registers one provider of each type. When two panels add the plugin, the first panel's value supplies the provider, so a field that the provider reads from the plugin is the first panel's. A provider that the application lists in `src/app.rs` takes the place of the plugin's.

A plugin can add another in `register`, and the panel adds that plugin's providers too. The providers are known before any configuration is read, so the panel calls `register` with the section's default to find them. A plugin that `register` adds under a setting needs its provider added in `providers`, whatever the setting says:

```text
the panel at `/admin` can't boot:
- the plugin `links` is added under a setting, which is read after the service providers are known, so its `LinksServiceProvider` isn't registered: add it in the `providers` of the plugin that adds `links`, whatever the setting says
```

The check reads the providers that plugins add. Keep the plugin's own in `providers`, not in another provider's, which the check can't see.

## Registration [#register]

`register` runs after the panel's builder, in the order of the panel's plugins, with the final configuration. A plugin that another adds follows the one that added it. Return the panel with the plugin's resources, pages, navigation, render hooks, widgets, routes, catalogs and asset modules, and with what it adds to every resource through `resources_with`.

Keep `register` free of side effects, since the panel also runs it to collect the [service providers](#installation). What a plugin adds goes through the same checks as the application's own, and each problem names the plugin.

## The panel's settings [#settings]

Some setters add to what the panel holds. Others hold one value, which the panel or one plugin sets, and a few are the host's alone.

### Settings that add up

| Setter | How contributions combine |
|---|---|
| `navigation_group`, `navigation_groups` | Groups follow those declared before. A group whose label has the key of one declared before, a catalog's key or the words themselves, keeps that group's place and settings, and fills in those it left unset. |
| `navigation_item` | Sidebar items beside the resources' |
| `multi_factor_authentication_provider` | A second factor after the panel's providers, or the panel's only one |
| `content_security_policy` | Sources to allow in a directive, beside those allowed before |
| `widget`, `widget_with` | [Home dashboard widgets](#widgets) after the dashboard's own |
| `resources_with` | [Actions, columns and filters](../../resources/pages.md#add-actions-and-columns-to-every-resource) on every resource, the plugins' resources among them, after those added before |
| `authorize_with` | An [authorization hook](../../users-and-access/authorization.md#answer-before-the-policies) that answers before the policies, after the hooks added before |
| `catalog` | A [catalog](#labels-and-translations), which the panel registers once, however many plugins add it |

`SupplierCatalog` adds the **Catalog** group and a link to the supplier's catalog. It also allows the supplier's product images with `Directive::ImgSrc`.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/7]{meta='title="src/admin/plugins/supplier_catalog.rs"'}

Shop gives **Catalog** the `Store` icon, so the group keeps its icon and place, and the link joins its items. On a panel without that group, the plugin adds it with `Package`. The panel's policy keeps every source that the panel allowed, since the setter only adds.

A [second factor's provider](../../users-and-access/mfa.md#add-a-provider-of-your-own) whose ID another provider has fails the boot, whoever adds it.

### Settings of one value

A panel's later call replaces its earlier one. A plugin sets one of these only where the panel and the other plugins leave it unset:

- The brand's name and logos, the favicon, the touch icon and the manifest, `colors`, `theme`, the default theme mode and the theme switcher, `theme_color`, the fonts and `density`
- The content widths, the sidebar, the sub-navigation's position, where the toasts and the bell sit, `navigation_with` and the home URL
- The panel's path, domain and renderer, and `without_ui`
- The locale and its resolver, the formatting locale, the time zone, `on_locale_changed` and `translation_driver`
- Where the [Content Security Policy](../deployment/csp.md#collect-violation-reports) reports go
- Login, registration, password reset and confirmation, social login, the profile and `multi_factor_authentication` as a whole, the login limit and `timebox`, the route slugs, `user_name_with` and `user_avatar_with`
- The tenant and its domain, slug attribute, route prefix, registration, profile and billing
- `form_defaults`, the resources' redirects after a create and a save, the files disk and the upload limit, the session lock and its wait, the activity log, saved views, collaborative drafts, database notifications, the global search's debounce and keys, and the retention of exports
- The MCP server, the HTTP API, the OAuth server and the access tokens

When the panel and a plugin both set `colors`, the report names both owners:

```text
the panel at `/admin` can't boot:
- the `midnight-theme` plugin: it sets `colors`, which the panel sets as well: keep one, by dropping the panel's or by configuring the plugin without its own
```

Drop the panel's `colors` to take the plugin's, or configure the plugin without its colors through one of its setters. Two plugins that set one value get the same report, which names the other plugin.

### Settings that only the host sets

A plugin's `register` takes the panel with all its setters, so the host could miss a call that weakens security. The boot refuses a plugin that makes one of these calls, whatever the host set:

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

If your plugin needs one, name it in the README with what it gives up. The application then decides, and makes the call on its own panel.

## Labels and translations

A plugin labels what it adds with a [catalog](../../panels/languages.md#label-your-own-fields-from-a-catalog) of its own, an enum that derives `halogen::Catalog` with each locale's messages, and registers it in `register` with `panel.catalog::<C>()`. `Label::count` and `Label::with` word a counted message, or one with values, in the locale of each request that shows it. An element's words go in its props as `Label`s, as [Give the elements words in each locale](build.md#give-the-elements-words-in-each-locale) shows.

A plugin can't know the locales of the panels that install it, so the catalog that its `register` adds needs `en` alone. In a locale of the panel that the catalog lacks, and for a key that a locale leaves out, its words read in `en`. List the plugin's locales in its README. The boot refuses a plugin's catalog that lacks `en` or one of its keys there, and a message whose key the catalog doesn't declare:

```text
the panel at `/admin` can't boot:
- the `stock-alerts` plugin: the `StockAlertsText` catalog's `en` messages lack `download`
```

Export the catalog's enum. The application gives the catalog a locale that it lacks, or rewords some of its messages, with the panel's `catalog_translations::<C>(locale, json)`, as Laravel keeps a package's in `lang/vendor/<package>/<locale>.json`. Those messages come before the catalog's own, in that panel's requests and the jobs that those queue.

A catalog that the application registers itself needs every locale of the panel, a plugin's catalog too when the host's builder adds it. [Register every used catalog](../../panels/languages.md#register-every-used-catalog) lists those checks, and how to translate a plugin's catalog.

## Fields over the plugin's own rows [#related-values]

A plugin's field can keep its value in rows of its own, such as a media collection, a type of tags or a reorder point, with no column on the application's model. Implement [`RelatedValue<M>`](https://docs.rs/halogen/latest/halogen/form/trait.RelatedValue.html) and give it to `CustomField::related`, `TextColumn::related` or `CustomColumn::related`. `TextEntry::related` and `CustomEntry::related` show what the View page loads through the field.

The field's rules, visibility and conditions gate the value as they gate a column's, and its save runs in the record's transaction. `check` receives the record that an edit changes, so it refuses an item of another record, and `version` says what of the value the edit page's version covers. [Keep a related value in your own tables](../extending/custom-components.md#keep-a-related-value-in-your-own-tables) lists what the value implements, and [Keep a product's reorder point](build.md#keep-a-products-reorder-point) builds one.

A page of the plugin's over its own table filters by the values that its rows hold. A select filter reads those choices for the user on each visit with [`options_with`](../tables/select-filter.md#options_with), outside the resource's schema.

The application's own lists filter by the plugin's rows through a [`PanelFilter`](../../resources/pages.md#add-a-filter), which `resources_with` adds to each resource with `add_filter`, such as the products by a plugin's tags. Its `keys` callback queries the plugin's tables alone and selects the keys of the records to keep.

## Dashboard widgets [#widgets]

`Panel::widget::<W>()` appends a widget to the home dashboard, and `widget_with` takes its options, such as `eager` and `visible_for`. The widget has `Filters = ()`, since it reads no dashboard's filters.

This `StockAlerts` variant registers `OutOfStock`. Its async `content` scopes the product query to the viewer and counts the active products without stock, in a `StatsOverviewWidget` of one stat.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/9]{meta='title="src/admin/plugins/stock_alerts.rs"'}

A home dashboard that declares the same widget keeps it once, in its own place. To leave it out, bring the plugin's `OutOfStock` into scope in `src/admin/dashboard.rs`. This `ShopDashboard` loads the overview eagerly, adds two charts and leaves out the plugin's widget.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/10]{meta='title="src/admin/dashboard.rs"'}

A dashboard at a slug of its own shows none of the panel's widgets, and without a home dashboard they show nowhere. The boot refuses a widget registered twice, one placed `on` a resource's page, and two widget types of one name. Only a home dashboard takes `without`, and only for a widget that the panel adds:

```text
the panel at `/admin` can't boot:
- ShopDashboard leaves out the widget `out-of-stock`, which the panel doesn't add: drop the `without`
```

A custom widget's component goes through the same asset module check as the plugin's other components. [Build a dashboard](../../widgets/dashboards.md) describes the grid.

## Startup hook [#boot]

`boot` runs once the panel has passed its boot check, with the complete panel and the resolved configuration. This version of `StockAlerts` reads the [`StockAlertsConfig` section](#config). It refuses a panel with tenants, since its query counts the whole catalog, and a threshold under one unit.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/12]{meta='title="src/admin/plugins/stock_alerts.rs"'}

An error stops the startup. The panel's `on_boot` callbacks run after the plugins' boots and receive the same `AnyPanel`. Load the data of a user or a request in that request, never at boot.

| Getter | Result |
|---|---|
| `id` | The panel's ID, such as `admin` |
| `path` | Its path, such as `/admin` |
| `domain` | The only host that it answers on, if it has one |
| `renderer` | Its renderer's ID, if it has one |
| `locale`, `locales` | Its default locale, and the locales that it has messages for |
| `has_tenancy`, `tenant_model` | Whether its users work inside tenants, and the tenant model's `TypeId` |
| `resources`, `has_resource::<R>()` | Each resource's identity, its plugins' among them, and whether it registered `R` |
| `plugin_ids`, `has_plugin::<P>()` | Its plugins' IDs, and whether it added `P` |

## Adding a plugin

Plugins bind to the panel ID in effect when the panel adds them, so a custom ID comes right after `Panel::new`. Changing it later fails the boot:

```text
`.id::<Write>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

## Routes

`Panel::routes` takes guests and signed-in users alike, and `authenticated_routes` only the users whom the panel admits. Both run under the panel's path, through its session, locale, CSRF, Inertia and Content Security Policy middleware.

This `panel` function registers `GET /stock-alerts/status` under the panel's path, whose async handler returns `ok`. Keep the panel's renderer when you add routes.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/14]{meta='title="src/admin/mod.rs"'}

A fixed route answers before a resource's slug. Each handler authorizes its own operation beyond the panel's admission. A plugin's routes sit outside the tenant group and identify no tenant, so use a tenant's page for records that a tenant owns.

## Asset modules

A plugin's components come from its own modules, which `register` adds with `asset_module`. The panel takes the plugin's modules for its renderer, and the plugin's custom-element modules only when the plugin has no module for that renderer. One component can then ship as a React component and as a custom element under one name. Two of the panel's modules that list one name fail the boot. [Targets](../extending/asset-modules.md#targets) shows a plugin with both kinds.

A plugin's module that lists `components` or `pages` loads with the pages that show one of them, such as the forms that hold its field or the pages that its render hook names. The icons and editor extensions that such a module registers are there on those pages alone. Register them in a module of their own that lists no components or pages, which loads with every page. [Loading and versions](../extending/asset-modules.md#loading-and-versions) lists which pages load each module.

## Stylesheets

`AssetModule::stylesheets` links a module's CSS after the base stylesheet, on the pages that load the module, and `Panel::stylesheet` links the panel's own files last, on every page, so the application's rules win over the plugin's. A stylesheet that several modules list is linked once.

The boot checks a local file, and the page loads it at its content's hash. A URL on another origin needs the policy's `style-src` to allow it, which the plugin adds with `content_security_policy(Directive::StyleSrc, [..])`. For utilities over the panel's tokens, [compile the plugin's stylesheet](../extending/asset-modules.md#styling-a-plugin) on `@halogenhq/core/plugin.css`.

## A plugin of any panel

A plugin that needs no ability of the application implements `Plugin<U, P>` for every `U: PanelUser` and `P: PanelId`. `StatusLink` adds a sidebar item that opens the shop's status page in a separate tab.

::include[../../../rust/examples/shop/docs/plugins/src/reference.rs#plugins/reference/15]{meta='title="src/lib.rs"'}

A plugin for one user type and panel implements `Plugin<User, Write>`, and the panel selects `Write` before it adds the plugin.

## Tenants

Each resource that a plugin adds to a panel with tenants says who owns its records, or shares them explicitly. Otherwise the boot fails:

```text
the `low-stock` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

A plugin's route identifies no tenant by itself. A plugin that can't serve a panel with tenants refuses it in `boot` with `AnyPanel::has_tenancy`.

## Write events

A plugin listens to the resources' [write events](../reference/events.md#write-events) with listeners that its service provider registers. A listener marked `at_dispatch` runs inside the write's transaction, so its own writes commit or roll back with the record. An event names its resource by slug, so a plugin that follows one of the application's resources compares the event's `resource` with that slug. `halogen::tenancy::id()` and `key` read the request's tenant.

An event's `changes` hold the form's columns that the write changed. An action that writes the plugin's own rows, such as a product's reorder point, reports each change with `halogen::action::changed(ActionChange::new(..))`. The record's `ActionRan`, or each record's `BulkActionRan` in a bulk run, carries it in `action_changes`, and the [activity log](../../resources/activity-log.md#record-an-actions-own-changes) shows it after the form's fields.

## Actions that call a service

A panel may run every action in a transaction, and a plugin can't tell which application does. An action that calls a service, such as a backup's storage or a health check's probe, takes [`without_database_transactions`](../actions/write-an-action.md#call-a-service) in its definition. The transaction would hold a connection and its locks for the length of the call, and a query from a thread or a task of the plugin's own can't join it, and fails. Test the action on a panel with `database_transactions()` and on one without.

## What the boot checks

| Problem | What the report names |
|---|---|
| A plugin added twice, or two of one ID | The plugin types and the ID |
| A config section that isn't set | The plugin and the section |
| A plugin added under a setting without its service provider | The plugin and the provider |
| An incompatible schema version | The plugin, the version that it declares and this Halogen's |
| A slug that a page or a resource shares | The slug and both owners |
| A setting of one value that the panel or another plugin sets as well | The plugin, the setting and the other owner |
| A security setting that only the host sets | The plugin and the setting |
| Two second factors of one ID | The provider's ID |
| A widget twice, placed `on` a resource's page, or two of one name | The widget's name |
| A `without` of a widget that the panel doesn't add | The dashboard and the widget |
| A plugin's catalog without `en`, or an `en` message that it lacks | The plugin, the catalog and the keys |
| A component that none of the plugin's loaded modules lists | The plugin, the component and the renderer |
| Two loaded modules that list one name | The modules and the name |
| An invalid namespace or a missing embedded file | The module and the path |
| A resource without tenant ownership | The resource and the tenant model |
| An action, column or filter that `resources_with` adds under a name that the resource uses, or a filter on a resource over a store | The resource and the name |
| Any other problem of what the plugin adds | The plugin, then the problem |

A missing section's report also says how to discover it:

```text
- the `stock-alerts` plugin: its config section `StockAlertsConfig` isn't set: derive `laravel::config::Section` for it, and discover it in the `config` of the service provider that the plugin adds in `providers`
```

Fix the reported problems together. The plugins' startup hooks run only once the panel passes. [Boot checks](../reference/boot-errors.md) lists the diagnostics.

## Testing

`assert_plugin_conforms::<User, R>(plugin)` takes the plugin's value, as `plugin_with` does, and checks it on an admin panel without tenants. That panel's database notifications are the test kit's `FixtureNotification`, so a plugin with a queued action boots. The check round-trips the schemas of the plugin's resources and render hooks, and with `contract-checks` it validates the props that the plugin sets once against the component schemas under `MANIFEST_DIR`. `assert_plugin_conforms_in::<P, R, _, _>(panel)` checks the plugin as your panel adds it, with the panel's ID, tenants and resources.

Neither runs the service providers or the async `boot`, nor reads public files, and both read the config section's default. Test the plugin with its deployment settings on your panel with `assert_panel_boots`, and its widget on the home dashboard with `assert_widget_visible::<W>()`. A standalone crate's feature tests run on `plugin_app`. [Test server extensions](../testing/extensions.md) covers each.

## See also

- How-to: [Build a plugin](build.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Reference: [Server events](../reference/events.md)
- Testing: [Test server extensions](../testing/extensions.md)
