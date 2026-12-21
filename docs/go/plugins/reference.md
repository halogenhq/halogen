---
title: Plugin registration and lifecycle
description: The Plugin interface, its versions and value per panel, what it reads, its settings and installation, registration, panel settings, widgets, boot, routes and checks.
type: reference
related:
  - plugins/build
  - plugins/install
  - extending/asset-modules
  - testing/index
  - reference/boot-errors
prerequisites:
  - plugins
filament: Plugin
---

`halogen.Plugin[U]` groups a panel's registrations under an ID and a schema version, and `halogen.PluginInstaller` installs what the plugin brings to the application. [Build a plugin](build.md) puts them together in a store feature, and the [package's API](https://pkg.go.dev/halogenhq.dev/halogen#Plugin) has the exact signatures.

## The interface [#the-trait]

A plugin is a value of its own type that implements `halogen.Plugin[U]`, and any of the interfaces beside it:

| Method | Of | Signature and role |
|---|---|---|
| `ID` | `Plugin[U]` | `func() string`, in kebab case, unique among the panel's plugins |
| `Schema` | `Plugin[U]` | `func() int`, the schema version that the plugin's assets were built for |
| `Register` | `Plugin[U]` | `func(panel *halogen.Panel[U])`, which adds what the plugin brings with the panel's setters |
| `Install` | `PluginInstaller` | `func(app *laravel.Registrar) error`, which reads the plugin's settings and adds its migrations, listeners and commands |
| `Boot` | `PluginBooter` | `func(app *laravel.Registrar, panel halogen.PanelInfo) error`, which refuses a panel that the plugin can't run in |
| `CheckSettings` | `PluginSettings` | `func() error`, which refuses a value configured in code that can't hold |

`U` is the panel's user type. A plugin for one application names it, as `models.User`, and a plugin for any application takes it as a type parameter.

A plugin that adds a link files it under the group that the panel gives it. This one reads the storefront's URL from `STOREFRONT_URL` in `Install`:

::include[../../../go/examples/shop/docs/plugins/reference/links/catalog_links.go#plugins/reference/1]{meta='title="admin/plugins/catalog_links.go"'}

## Identity [#id]

A panel refuses a plugin that it lists twice, two plugins of one ID, and an ID that isn't kebab case. Keep the ID the same across releases and in every language, since it also namespaces the plugin's embedded files and custom elements.

A plugin module's ID is its name without `halogen-`, as [Name the module](publish.md#name-the-crate) explains. `make:halogen-plugin --module` names an official plugin `halogen-<name>` and a community one `<vendor>-halogen-<name>`, so their IDs are `<name>` and `<vendor>-halogen-<name>`. Two modules of different names never share `/vendor/<id>/`.

## Schema version [#schema]

`Schema` states the contract that the plugin's assets implement, and each of its asset modules states the same number with `Schema(n)`. A plugin without browser modules states it too. The boot refuses:

- A plugin's module without a version.
- A module whose version differs from the plugin's.
- A plugin whose version differs from this Halogen's.

## Module version [#version]

`halogen:doctor` reports the release of the plugin's module beside its ID and schema version, which is the first thing a plugin's bug report asks for. The doctor finds it by the plugin type's package path in the build information that Go records in every binary, so a plugin sets nothing for it. A plugin of your application, or a module that a `replace` directive points at a directory, reports `(devel)`. Nothing checks it: the schema version alone decides whether the plugin's assets match this Halogen.

## Props' schemas [#manifest-dir]

The conformance check reads each component's `<name>.schema.json` from the `fs.FS` that `halogentest.AssertPluginConforms` takes. A plugin of your application passes `os.DirFS("resources/js/halogen")` from its test's directory. A plugin module passes the schemas that it ships, so its props are checked wherever the test runs.

## The plugin's value [#value]

`Plugins(value)` adds the plugin as its own setters built it, as Filament's `$panel->plugin(Plugin::make()->...)` does. The value belongs to the panel: two panels list the same plugin with two values, and each panel's `Register` call receives its own.

A setter takes what the application decides in code, such as a sidebar group, a render hook's place or a collection. It chains through a pointer receiver and is named by what it takes, as the panel's own setters are. What the deployment decides belongs to [`Install`](#config).

The plugin configures its resources and pages before it adds them, with setters such as a page's `NavigationGroup`, `Slug` and `NavigationSort`, and its own setters pass the application's choices on to them.

### The plugin's place in the panel [#placement]

[`halogen.Placement`](https://pkg.go.dev/halogenhq.dev/halogen#Placement) holds where the application files the plugin's resources and pages: in one of its [clusters](../../panels/navigation.md#clusters) with `Cluster(cluster)`, or under a sidebar group with `NavigationGroup(label)`. Keep one in the plugin's value, start it at the plugin's own group, and let the plugin's `Cluster` and `NavigationGroup` setters pass the application's choice to it.

In `Register`, a resource, a store resource, a custom page or a schema page takes it with its `Placement(&placement)` setter.

A cluster wins over a group. Its members go to the cluster's sub-navigation, under its path, and take no sidebar group. A link that the plugin adds to the sidebar beside them takes `SidebarGroup()`: the cluster's own group in a cluster, and the placement's group outside one. A zero `i18n.Label` is no group.

## What a plugin reads [#reading-the-plugin]

A plugin knows neither the application's models nor its configuration. In a page, a handler, a render hook or a job, it reads what it needs of the serving panel from the context:

| Call | Gives |
|---|---|
| `halogen.PluginOf[P](ctx)` | The value that the panel of the request, or of the request that dispatched the job, lists, as Filament's `Plugin::get()`. Elsewhere, such as in a command, the value of the first panel that registered with the plugin |
| `halogen.UserNameOf(ctx, user)` | The name that the panel's user menu shows: what [`UserNameFunc`](../../panels/configuration.md#navigation-and-appearance) gives, or else the user's `name` attribute, their login or their key |
| `i18n.Locale(ctx)` | The request's locale, such as `vi`, in which the plugin's own values show, such as a tag's name. `en` outside a request |
| `tenancy.ID(ctx)` | The request's tenant whatever its model, as `Publication:3`, the model's name and the key, and false outside a tenant |
| `tenancy.Key[K](ctx)` | The tenant's key as a `K`, such as `int64`, and false outside a tenant |

Store the user's name with what they did, such as who started a backup. Keep the plugin's own rows apart by the tenant's identity, such as a type of tags for each tenant.

This variation of the catalog links registers an authenticated route, which answers the group of its panel's value:

::include[../../../go/examples/shop/docs/plugins/reference/reading/catalog_links.go#plugins/reference/2]{meta='title="admin/plugins/catalog_links.go"'}

`PluginOf` fails when the panel of the request or the job lacks the plugin, or elsewhere when every panel does:

```text
halogen: no panel of the application has a plugin of type *plugins.CatalogLinks
```

## A panel's imports among the runs [#import-runs]

A queued import runs as a workflow, among the application's own runs that `workflow.Runs` lists. `imports.IsRun(run.Attributes)` tells an import's run by its labels. Its retry is the import's **Try again**, which checks whose import it is and that its [files are kept](../deployment/workers.md#resume-a-stopped-import). A plugin that lists the runs offers neither a retry nor a cancel of one.

## Settings [#config]

The deployment's settings are a type of the plugin's own. `Install` reads them from the registrar's environment and keeps them with `Services`:

::include[../../../go/examples/shop/docs/plugins/reference/settings/stock_alerts.go#plugins/reference/4]{meta='title="admin/plugins/stock_alerts.go"'}

A handler, a hook's `PropsFunc` or a job reads them with `laravel.ServicesOf[*Settings](ctx)`. `Register` runs before `Install`, when your code calls the panel's setters, so a registration that needs a setting reads it at request time, as the catalog link's `URLFunc` does. `Boot` reads it from the registrar's environment, as [Startup hook](#boot) shows.

A plugin without settings has no `Install`. When the deployment leaves out a setting that the plugin requires, or sets one that it can't run with, `Install` returns an error, which stops the startup.

## Installation [#installation]

A plugin installs what it brings through the panel that lists it, with no package of its own in `laravel.Options.Packages`. As the application starts, the panel's `Register` checks the panel, then calls `Install` of each of its plugins. `Install` runs once for the plugin's ID, however many panels list it, with the value of the first panel that does:

::include[../../../go/examples/shop/docs/plugins/reference/banner/plugin.go#plugins/reference/5]{meta='title="go/plugin.go"'}

The registrar adds the plugin's `Migrations`, `Listeners`, `Commands`, `Jobs` and `Services`, and its `Packages` adds a package that the plugin builds on, once for the application. The application's `migrate` runs the plugin's migrations among its own, in the order of their names. Laravel Go's [packages guide](https://laravel.com/go/docs/0.x/packages) documents the `Registrar`.

A plugin may list another in its `Register`, as a suite adds its parts. The panel installs each plugin that any plugin lists, so the parts' `Install` runs as the suite's does.

## Registration [#register]

`Plugins` calls each plugin's `Register` at once, in the order of the list, after the panel's setters that come before it in your code. A plugin that lists another registers it inside its own `Register`. `Register` adds the plugin's resources, pages, render hooks, routes, navigation items, widgets, catalogs, stylesheets and asset modules through the panel's own setters, and what it adds to every resource through `ResourcesFunc`. What it adds goes through the same checks as the application's own, and each problem names the plugin.

## The panel's settings [#settings]

A plugin sets the panel's settings with the setters that your panel uses. Some add to what the panel holds. The others hold one value, which your panel or one plugin sets, and a few are the host's alone.

### Settings that add up

| Setter | Adds |
|---|---|
| `NavigationGroups` | Sidebar groups after those declared before. A group whose label has the key of one declared before, a catalog's key or the words themselves, keeps that group's place, icon and collapsing, and fills in those it left unset |
| `NavigationItems` | Sidebar items beside the resources', after them in their group unless their sort says otherwise |
| `MultiFactorAuthenticationProvider` | A second factor after the panel's providers, or the panel's only one |
| `ContentSecurityPolicy` | Sources to allow in a directive, beside those that the panel and the plugins before it allowed |
| `Widgets` | [Home dashboard widgets](#widgets) after the dashboard's own |
| `ResourcesFunc` | Header, record and bulk actions, columns and filters on every resource, the plugins' resources among them, after those of the functions before, as [Add actions, columns and filters to every resource](../resources/list-page.md#add-actions-and-columns-to-every-resource) shows |
| `AuthorizeFunc` | A hook that answers the panel's policy checks ahead of the policies, after the hooks added before |
| `Catalog` | A [catalog](#labels-and-translations) of the plugin's labels, which the panel registers once |

A plugin that files its link under one of the shop's groups declares that group. A panel without the group gets it, and a panel with it keeps its own:

::include[../../../go/examples/shop/docs/plugins/reference/supplier/supplier_catalog.go#plugins/reference/7]{meta='title="admin/plugins/supplier_catalog.go"'}

Shop's panel declares Catalog with the `store` icon, so the group keeps that icon and its place, and the link joins its items. On a panel that declares no Catalog, the plugin's group follows the panel's groups with the `package` icon. The policy allows the supplier's images beside every source that the panel allowed, since the setter only adds.

A [second factor's provider](../../users-and-access/mfa.md#add-a-provider-of-your-own) fails the boot, whoever adds it, when its ID is `app`, `email` or `passkey`, or isn't kebab case.

### Settings of one value

A later call by your panel replaces its earlier one. A plugin sets one of these only where the panel and the other plugins leave it unset:

- The brand's name and logos, the favicon, the touch icon and the manifest, `Colors`, `Theme`, the default theme mode and `WithoutThemeSwitcher`, `ThemeColor`, the fonts and `Density`
- The content widths, the sidebar, the sub-navigation's position, where the toasts, the bell and the user menu sit, `NavigationFunc` and the home URL
- The panel's path, domain and renderer, and `WithoutUI`
- The locale and `LocaleFunc`, the formatting locale, the time zone, `OnLocaleChanged` and `TranslationDriver`
- Where the [Content Security Policy](../deployment/csp.md#collect-violation-reports) reports go
- Login and its field, registration, password reset and its pages, password confirmation, social login, the profile and `MultiFactorAuthentication` as a whole, the login limit and `Timebox`, the route slugs, `UserNameFunc` and `UserAvatarFunc`
- The tenant and its domain, slug attribute, route prefix, registration, profile and billing
- `FormDefaults`, the resources' redirects after a create and a save, the files disk and the upload limit, the session lock and its wait, the activity log, saved views, collaborative drafts, database notifications, the global search's debounce and keys, the retention of exports and `WorkbookImports`
- The MCP server, the HTTP API, the OAuth server and the access tokens

A plugin that sets one of them after your panel did, or after another plugin did, fails the boot. The error names the panel, the plugin and the setting:

```text
halogen: the admin panel: the midnight-theme plugin: it sets Colors, which the panel sets as well: keep one, by dropping the panel's or by configuring the plugin without its own
```

Drop your panel's `Colors` to take the plugin's, or configure the plugin without its colors through one of its setters. Two plugins that set one value get the same report, which names the other plugin.

### Settings that only the host sets

A plugin's `Register` takes the panel with all its setters, so the host could miss a call that weakens security. The boot refuses a plugin that makes one of these calls, whatever the host set:

| Setter | What it weakens |
|---|---|
| `GuestAccess` | Guests read the resources whose policies admit them |
| `AllowPublicFilesDisk` | Uploads, exports and failed import rows may sit on a public disk |
| `WithoutHistoryEncryption` | Pages stay readable in the browser's history after a logout |
| `WithoutSessionLock` | Writes of one session can overwrite each other |
| `ContentSecurityPolicyReportOnly` | The browser reports a violation without blocking it |

```text
halogen: the admin panel: the stock-alerts plugin: it sets GuestAccess, which only the host may set, since it weakens the panel's security: drop it from the plugin, and let its docs ask the host to call GuestAccess where the host wants it
```

If your plugin needs one, name it in the README with what it gives up. The application then decides, and makes the call on its own panel.

## Labels and translations

A plugin labels what it adds with a [catalog](../../panels/languages.md#label-your-own-fields-from-a-catalog) of its own, `i18n.NewCatalog`, and registers it in `Register` with the panel's `Catalog`. `LabelCount` and `LabelWith` word a counted message, or one with values, in the locale of each request that shows it. An element's words go in its props as `i18n.Label`s, as [Give the elements words in each locale](build.md#give-the-elements-words-in-each-locale) shows.

A plugin can't know the locales of the panels that install it, so the catalog that its `Register` adds needs `en` alone. In a locale of the panel that the catalog lacks, and for a key that a locale leaves out, its words read in `en`. List the plugin's locales in its README. The boot refuses a plugin's catalog that lacks `en` or one of its keys there, and a message whose key the catalog doesn't declare:

```text
halogen: the admin panel: the stock-alerts plugin: the stock-alerts catalog's en messages lack "download"
```

The application gives the catalog a locale that it lacks, or rewords some of its messages, with the panel's `CatalogTranslations(catalog, locale, json)`, as Laravel keeps a package's in `lang/vendor/<package>/<locale>.json`. Those messages come before the catalog's own, in that panel's requests and the jobs that those queue.

A catalog that the application registers itself needs every locale of the panel, a plugin's catalog too when your code adds it with `Catalog`. [Register every used catalog](../../panels/languages.md#register-every-used-catalog) lists those checks, and how to translate a plugin's catalog.

## Fields over the plugin's own rows [#related-values]

A plugin's field can keep its value in rows of its own, such as a media collection, a type of tags or a reorder point, with no column on the application's model. Implement `form.RelatedValue` and give it to `form.NewRelatedCustomField`, `table.NewRelatedTextColumn` or `table.NewRelatedCustomColumn`. `entries.NewRelatedTextEntry` and `entries.NewRelatedCustomEntry` show what the View page loads through the field.

The field's rules, visibility and conditions gate the value as they gate a column's, and its save runs in the record's transaction. `form.RelatedChecker`'s `Check` receives the record that an edit changes, so it refuses an item of another record, and `form.RelatedVersioner`'s `Version` says what of the value the edit page's version covers. [Keep a related value in your own tables](../extending/custom-components.md#keep-a-related-value-in-your-own-tables) lists what the value implements, and [Keep a product's reorder point](build.md#keep-a-products-reorder-point) builds one.

A page of the plugin's over its own table filters by the values that its rows hold. A select filter reads those choices for the user on each visit with [`OptionsFunc`](../tables/select-filter.md#options_with), outside the resource's schema.

The application's own lists filter by the plugin's rows through a [`halogen.NewPanelFilter`](../resources/list-page.md#add-a-filter), which `ResourcesFunc` adds to each resource with `AddFilter`, such as the products by a plugin's tags. Its function queries the plugin's tables alone and selects the keys of the records to keep.

## Dashboard widgets [#widgets]

`Panel.Widgets` adds widgets to the home dashboard, after the widgets that the dashboard lists, as Filament's `$panel->widgets()` does. `widgets.New(w)` sets a widget's options as a dashboard's do, such as `Eager()` or `VisibleFor`. The widget reads no dashboard's filters, so its context's filters are `struct{}`:

::include[../../../go/examples/shop/docs/plugins/reference/widgets/stock_alerts.go#plugins/reference/9]{meta='title="admin/plugins/stock_alerts.go"'}

The home dashboard leaves out each of the panel's widgets whose name its `WithoutPanelWidgets` lists. A widget's name is its type's in kebab case, so the `OutOfStock` widget is `out-of-stock`:

::include[../../../go/examples/shop/docs/plugins/reference/dashboard/dashboard.go#plugins/reference/10]{meta='title="admin/dashboard.go"'}

A dashboard at a slug of its own shows none of the panel's widgets, and without a home dashboard they show nowhere. The boot refuses two widgets of one name on the home dashboard, a `WithoutPanelWidgets` on a dashboard at a slug, and one that names a widget that the panel doesn't add:

```text
halogen: the admin panel's home dashboard leaves out the widget out-of-stock, which the panel's Widgets don't add
```

A custom widget's component goes through the same asset module check as the plugin's other components. [Build a dashboard](../../widgets/dashboards.md) describes the grid.

## Startup hook [#boot]

`Boot` runs for each panel that lists the plugin, once that panel's boot check has passed and its plugins have installed. It receives the application's registrar and the panel as its plugins made it, and refuses what the plugin can't run with.

Only one panel's value installs, so a value can't rely on what `Install` kept on it. `app.Env()` and `app.Config()` give every panel's value the deployment's settings. This version of Stock alerts refuses a panel with tenants, since its query counts the whole catalog, and a threshold below one unit:

::include[../../../go/examples/shop/docs/plugins/reference/boot/stock_alerts.go#plugins/reference/12]{meta='title="admin/plugins/stock_alerts.go"'}

An error stops the startup, and names the panel and the plugin:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the shops panel's stock-alerts plugin: the panel shops has tenants, and Stock alerts counts every store's products
```

The panel's own `OnBoot` functions run after its plugins' boots and read the same `PanelInfo`. Load the data of a user or a request in that request, never at boot.

| Field or method | Holds |
|---|---|
| `ID` | The panel's ID, such as `admin` |
| `Path` | Its path, such as `/admin` |
| `Domain` | The only host that it answers on, empty for every host |
| `BrandName` | Its brand's name |
| `Renderer` | Its renderer, whose `ID()` names it, such as `react`, or nil |
| `Locale`, `Locales` | Its default locale, and the locales that it has messages for |
| `HasTenancy()`, `TenantModel` | Whether its users work inside tenants, and the tenant model's `reflect.Type` |
| `Resources`, `HasResource(slug)` | Its resources' slugs and labels, its plugins' among them, and whether it has one of a slug |
| `Plugins`, `HasPlugin(id)` | Its plugins' IDs, and whether it lists one of an ID |

## Adding a plugin

`Plugins` takes values of `halogen.Plugin[U]` for the panel's user type, so the compiler refuses a plugin of another user type. The panel's ID is `halogen.NewPanel`'s first argument, so a plugin's `Register` always sees it. The boot refuses a value that the panel lists twice:

```text
halogen: the admin panel: the stock-alerts plugin (*plugins.StockAlerts) is added twice: add it once
```

## Routes

`Panel.Routes` mounts routes for guests and users alike, and `AuthenticatedRoutes` only for the signed-in users whom the panel admits. Both run under the panel's path, through its session, locale, CSRF, Inertia and Content Security Policy middleware. The routes' names join the panel's prefix, `halogen.admin.`:

::include[../../../go/examples/shop/docs/plugins/reference/routes/panel.go#plugins/reference/14]{meta='title="admin/panel.go"'}

A fixed route answers before a resource's slug. Each handler authorizes its own operation beyond the panel's admission, as Stock alerts' download does with `auth.Authorize`. A plugin's routes sit outside the tenant group and identify no tenant, so use a tenant's page for records that a tenant owns.

## Asset modules

A plugin's components come from its own modules, which `Register` adds with `AssetModules`. The panel takes the plugin's modules for its renderer, and the plugin's custom-element modules only when the plugin has no module for that renderer. One component can then ship as a React component and as a custom element under one name. Two of the panel's modules that list one name fail the boot. [Targets](../extending/asset-modules.md#targets) shows a plugin with both kinds.

A plugin's module that lists `Components` or `Pages` loads with the pages that show one of them, such as the forms that hold its field or the pages that its render hook names. The icons and editor extensions that such a module registers are there on those pages alone. Register them in a module of their own that lists no components or pages, which loads with every page. [Loading and versions](../extending/asset-modules.md#loading-and-versions) lists which pages load each module.

## Stylesheets

`AssetModule.Stylesheets` links a module's CSS after the panel's stylesheet, on the pages that load the module, and `Panel.Stylesheet` links CSS of its own after the modules', on every page, so the application's rules win over the plugin's. The page links each URL once, however many modules list it.

The boot checks a local file, and the page loads it at its content's hash. A URL on another origin needs the policy's `style-src` to allow it, which the plugin adds with `ContentSecurityPolicy(halogen.DirectiveStyleSrc, …)`. A plugin compiles its stylesheet on `@halogenhq/core/plugin.css` with the Tailwind CLI, as [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows.

## A plugin of any panel

A plugin that is generic over the user type serves every panel. A panel's users meet the constraint `auth.Authenticatable`, and a plugin that needs more of the user names an interface of its own that embeds it:

::include[../../../go/examples/shop/docs/plugins/reference/statuslink/plugin.go#plugins/reference/15]{meta='title="go/plugin.go"'}

The application lists it as `statuslink.New[models.User]()`. A plugin for one user type takes `*halogen.Panel[models.User]` in its `Register` instead.

## Tenants

A resource that a plugin adds to a panel with tenants says which tenant owns its records, or the boot fails:

```text
halogen: the shops panel's catalog-tags plugin's tags resource doesn't say which tenant owns its records: name what holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope
```

A plugin's route identifies no tenant by itself. A plugin that can't serve a panel with tenants refuses it in `Boot` with `HasTenancy`.

## Write events

A plugin listens to the resources' [write events](../reference/events.md#write-events) with the listeners that its `Install` adds with `Listeners`. A listener that `laravel.ListenAtDispatch` makes runs inside the write's transaction, so its own writes commit or roll back with the record. An event names its resource by slug, so a plugin that follows one of the application's resources compares the event's `Resource` with that slug. `tenancy.ID` and `tenancy.Key` read the request's tenant.

An event's `Changes` hold the form's fields that the write changed. An action that writes the plugin's own rows, such as a product's reorder point, reports each change with `action.Changed(ctx, action.NewChange(..))`. The run's `ActionRan`, or each record's `BulkActionRan` in a bulk run, holds it in `ActionChanges`, and the [activity log](../resources/activity-log.md#record-an-actions-own-changes) shows it after the form's fields.

## Actions that call a service

A panel may run every action in a transaction, and a plugin can't tell which application does. An action that calls a service, such as a backup's storage or a health check's probe, takes [`WithoutDatabaseTransactions`](../actions/write-an-action.md#call-a-service) in its definition. The transaction would hold a connection and its locks for the length of the call, and on PostgreSQL a query that fails would fail each query after it. Test the action on a panel with `DatabaseTransactions()` and on one without.

## What the boot checks

| Check | The report names |
|---|---|
| A plugin listed twice, or two of one ID | The plugins and the ID |
| An ID that isn't kebab case | The plugin and the ID |
| An incompatible schema version | The plugin, its bundle's version and this Halogen's |
| A plugin's module without a version, or with another than the plugin's | The plugin and the module |
| A slug that a page or a resource shares | Both owners and the slug |
| A setting of one value that the panel or another plugin sets as well | The plugin, the setting and the other owner |
| A security setting that only the host sets | The plugin and the setting |
| A second factor whose ID isn't the provider's own in kebab case | The ID |
| Two widgets of one name, or a `WithoutPanelWidgets` that leaves out no widget of the panel | The widget's name |
| A plugin's catalog without `en`, or an `en` message that it lacks | The plugin, the catalog and the keys |
| A translation that names a key that the catalog doesn't declare | The locale, the catalog and the keys |
| A component that the plugin's loaded modules don't list | The owner, the component and the renderer |
| Two loaded modules that list one name | Both modules and the name |
| A module's embedded file, stylesheet or namespace | The module and the path |
| A resource without tenant ownership | The resource |
| An action, column or filter that `ResourcesFunc` adds under a name that the resource uses, or a filter on a resource over a record store | The panel, the resource and the name |
| A value that `CheckSettings` refuses | The panel, the plugin and the error |
| A `Boot` method of another signature than `PluginBooter`'s, which the panel couldn't call | The panel and the plugin |
| Any other problem of what the plugin adds | The plugin, then the problem |

The panel reports every problem of the check at once, joined with `errors.Join`. `Install` and `Boot` run once the check passes, and their errors stop the startup with the panel's and the plugin's names. [Diagnose a failed boot](../reference/boot-errors.md) lists the diagnostics.

## Testing

`halogentest.AssertPluginConforms(t, panel, id, schemas)` checks the plugin of `id` as `panel` lists it, with the value that the test configures:

- The panel boots, as `AssertPanelBoots` checks.
- The plugin's schema version is this Halogen's.
- Its resources' and render hooks' schemas read as the contract describes them.
- The props that the panel sets once on the plugin's components match their schemas in `schemas`.

The test builds the panel with any ID, with tenants, or with the application's resources that a plugin generic over them needs. A panel with a queued action shows database notifications, so give it the test kit's with `DatabaseNotifications(halogentest.FixtureNotifications())`. The check runs neither `Install` nor `Boot`, and reads nothing from the public directory. Test a configured value, its branches and its startup on your panel:

- `halogentest.AssertPanelBoots` reports a setting that your panel and the plugin both set, and what `CheckSettings` refuses.
- `laravel.New` returns the errors of `Install` and of each panel's `Boot`.
- `halogentest.AssertWidgetVisible[W]` finds a plugin's widget on your home dashboard.

[Test server extensions and stores](../testing/extensions.md) covers a plugin module's own tests, with `halogentest.FixtureMigrations` for the notifications' table.

## See also

- How-to: [Build a plugin](build.md)
- How-to: [Package and publish a plugin](publish.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Reference: [Server events](../reference/events.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
