---
title: Plugin registration and lifecycle
description: The Plugin interface, its versions and value per panel, settings, installation, registration, the settings and widgets it adds, boot, routes and checks.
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

`halogen.Plugin[U]` groups a panel's registrations under an ID and a schema version. `halogen.PluginInstaller` installs what the plugin brings to the application. [Build a plugin](build.md) walks through a complete store feature, and the [package's API](https://pkg.go.dev/halogenhq.dev/halogen#Plugin) has the exact signatures.

## The trait

A plugin is a value of its own type that implements `halogen.Plugin[U]`, and any of the interfaces beside it:

| Method | Of | Signature and role |
|---|---|---|
| `ID` | `Plugin[U]` | `func() string`, in kebab case, unique among a panel's plugins |
| `Schema` | `Plugin[U]` | `func() int`, the schema version that the plugin's assets were built for |
| `Register` | `Plugin[U]` | `func(panel *halogen.Panel[U])`, which adds what the plugin brings with the panel's setters |
| `Install` | `PluginInstaller` | `func(app *laravel.Registrar) error`, which reads the plugin's settings and adds its migrations, listeners and commands |
| `Boot` | `PluginBooter` | `func(app *laravel.Registrar, panel halogen.PanelInfo) error`, which refuses a panel that the plugin can't run in |
| `CheckSettings` | `PluginSettings` | `func() error`, which refuses a value configured in code that can't hold |

The value holds what the application sets in code. `U` is the panel's user type. A plugin for one application declares it as `models.User`, and a plugin for any application takes it as a type parameter.

A plugin that adds a configured link files it under the group that the panel gives it:

::include[../../../go/examples/shop/docs/plugins/reference/links/catalog_links.go#plugins/reference/1]{meta='title="admin/plugins/catalog_links.go"'}

## Identity [#id]

A panel refuses two plugins with one ID, the same plugin listed twice, and an ID that isn't kebab case. Keep the ID the same across a plugin's releases and in both editions, since it also namespaces the plugin's embedded files and custom elements.

A plugin module's ID is its name without `halogen-`, as [Name the module](publish.md#name-the-crate) explains. `make:halogen-plugin --module` names an official plugin `halogen-<name>` and a community one `<vendor>-halogen-<name>`, so their IDs are `<name>` and `<vendor>-halogen-<name>`. Two modules of different names never share `/vendor/<id>/`.

## Schema version [#schema]

`Schema` states the contract that the plugin's assets implement, and each of its asset modules states the same number with `Schema(n)`. The boot refuses:

- A plugin's module without a version.
- A module whose version differs from the plugin's.
- A plugin whose version differs from this Halogen's.

A plugin without browser modules still states its version.

## Module version [#version]

`halogen:doctor` reports the release of the plugin's module beside its ID and schema version, which is the first thing a plugin's bug report asks for. The doctor finds it by the plugin type's package path in the build information that Go records in every binary, so a plugin sets nothing for it. A plugin of your application, or a module that a replace directive points at a directory, reports `(devel)`. Nothing checks it: the schema version alone decides whether the plugin's assets match this Halogen.

## Props' schemas [#manifest-dir]

The conformance check reads each component's `<name>.schema.json` from the `fs.FS` that `halogentest.AssertPluginConforms` takes. A plugin of your application passes `os.DirFS("resources/js/halogen")` from its test's directory. A plugin module passes the schemas that it ships, read from its own directory in its own tests, so its props are checked wherever the test runs.

## The plugin's value [#value]

`Plugins(value)` adds the plugin as its own setters built it, as Filament's `$panel->plugin(Plugin::make()->...)` does. The value belongs to the panel: two panels list the same plugin with two values, and each panel's `Register` call receives its own.

A setter takes what the application decides in code, such as a sidebar group, a render hook's place or a collection. It chains through a pointer receiver and is named by what it takes, as the panel's own setters are. A setting that the deployment decides belongs to `Install`.

A plugin's resources and pages are values that the plugin configures before it adds them, with setters such as a page's `NavigationGroup`, `Slug` and `NavigationSort`. A plugin's own setters pass the application's choices on to them.

### The plugin's place in the panel [#placement]

[`halogen.Placement`](https://pkg.go.dev/halogenhq.dev/halogen#Placement) holds where the application files the plugin's resources and pages: one of its clusters with `Cluster`, or a sidebar group with `NavigationGroup`. Keep one in the plugin's value, starting from the plugin's own group, and let the plugin's `Cluster` and `NavigationGroup` setters pass the application's choice to it.

In `Register`, a resource, a store resource, a custom page or a schema page takes it with its `Placement` setter. In a cluster, their items go to the cluster's sub-navigation and take no group. A link that the plugin adds to the sidebar beside them takes `SidebarGroup()`: the cluster's own group in a cluster, or else the placement's.

## Reading the plugin [#reading-the-plugin]

A plugin's page, handler and render hook read the value that the request's panel listed with `halogen.PluginOf[P](ctx)`, as Filament's `Plugin::get()` does. A job reads the value of the panel whose request dispatched it, since the job carries that panel's ID. Anywhere else, such as in a command, `PluginOf` reads the value of the first of the application's panels that registered with the plugin:

::include[../../../go/examples/shop/docs/plugins/reference/reading/catalog_links.go#plugins/reference/2]{meta='title="admin/plugins/catalog_links.go"'}

It fails when the panel of the request or the job lacks the plugin, or elsewhere, when every panel does:

```text
halogen: no panel of the application has a plugin of type *plugins.CatalogLinks
```

`halogen.UserNameOf(ctx, user)` names a user as the same panel's user menu does: what the application gives [`UserNameFunc`](../panels/configuration.md#navigation-and-appearance), or else the user's `name` attribute, their login or their key. Store it with what the user did, such as who started a backup, since the plugin can't read the application's model.

## Settings [#config]

The deployment's settings are a type of the plugin's own. `Install` reads them from the registrar's environment and keeps them with `Services`:

::include[../../../go/examples/shop/docs/plugins/reference/settings/stock_alerts.go#plugins/reference/4]{meta='title="admin/plugins/stock_alerts.go"'}

A handler, a hook's `PropsFunc` or a job reads them with `laravel.ServicesOf[*Settings](ctx)`. `Register` runs before `Install`, when your code calls the panel's setters. A registration that needs a setting reads it at request time, as the catalog link's `URLFunc` does. `Boot` reads it from the registrar's environment, as [Startup hook](#boot) shows.

A plugin without settings has no `Install`. When the deployment leaves out a setting that the plugin requires, or sets one that it can't run with, `Install` returns an error, which stops the startup.

## Installation [#installation]

A plugin installs what it brings to the application through the panel that lists it, with no package of its own in `laravel.Options.Packages`. As the application starts, the panel's `Register` checks the panel, then calls `Install` of each of its plugins. `Install` runs once for the plugin's ID, however many panels list it, with the value of the first panel that does:

::include[../../../go/examples/shop/docs/plugins/reference/banner/plugin.go#plugins/reference/5]{meta='title="go/plugin.go"'}

The registrar adds the plugin's `Migrations`, `Listeners`, `Commands`, `Jobs` and `Services`. Its `Packages` adds another package that the plugin builds on, once for the application. The application's `migrate` runs the plugin's migrations among its own, in the order of their names. Laravel for Go's [packages guide](https://laravel.com/go/docs/0.x/packages) documents what the `Registrar` offers.

A plugin may list another in its `Register`, as a suite adds its parts. The panel installs each plugin that any plugin lists, so the parts' `Install` runs like the suite's.

## Registration [#register]

`Register` adds the plugin's resources, pages, render hooks, routes, navigation items, widgets, stylesheets and asset modules through the panel's own setters. `Plugins` calls it at once, in the order of the list, after the panel's setters that come before it in your code. A plugin that lists another registers it inside its own `Register`. What a plugin adds goes through the same checks as the application's own, and the boot report names the plugin beside each problem that it causes.

## The panel's settings [#settings]

A plugin sets the panel's settings with the setters that your panel uses. Some setters add to what the panel holds. The others hold one value, which your panel or one plugin sets.

### Settings that add up

| Setter | Adds |
|---|---|
| `NavigationGroups` | Sidebar groups, after those declared before. A group whose label has the key of one declared before, a catalog's key or the words themselves, keeps that group's place, icon and collapsing, and adds those it left unset |
| `NavigationItems` | Sidebar items beside the resources', after them in their group unless their sort says otherwise |
| `MultiFactorAuthenticationProvider` | A second factor after the panel's providers, or the panel's only one when it has none |
| `ContentSecurityPolicy` | Sources to allow in a directive, beside those that the panel and the plugins before it allowed |
| `Widgets` | Widgets of the home dashboard, after the dashboard's own, as [Dashboard widgets](#widgets) describes |
| `ResourcesFunc` | Header, record and bulk actions and columns on every resource's pages, the plugins' resources among them, as [Add actions and columns to every resource](../resources/list-page.md#add-actions-and-columns-to-every-resource) shows |
| `AuthorizeFunc` | A hook that answers the panel's policy checks ahead of the policies, after the hooks added before |

A plugin that files its link under one of the shop's groups declares that group. A panel without the group gets it, and a panel with it keeps its own:

::include[../../../go/examples/shop/docs/plugins/reference/supplier/supplier_catalog.go#plugins/reference/7]{meta='title="admin/plugins/supplier_catalog.go"'}

Shop's panel declares Catalog with the `store` icon, so the group keeps that icon and its place, and the link joins its items. On a panel that declares no Catalog, the plugin's group follows the panel's groups with the `package` icon. The policy allows the supplier's images beside every source that the panel allowed, since the setter can only add.

A [provider of a second factor](../users-and-access/mfa.md#add-a-provider-of-your-own) fails the boot, whoever adds it, when its ID is `app`, `email` or `passkey`, or isn't kebab case.

### Settings of one value

Every other setting holds one value:

- the brand's name and logos, the favicon, the touch icon and the manifest, `Colors`, `Theme`, the default theme mode and the theme switcher, `ThemeColor`, the fonts, `Density`, the content widths and the sidebar
- the panel's path, domain and renderer, its locale, formatting locale and time zone, the tenants' settings and billing, the home URL and `NavigationFunc`
- where the [Content Security Policy](../deployment/csp.md#collect-violation-reports) reports go
- the login and password reset pages, the login, registration and password reset slugs, the login field and its limit, the profile and `MultiFactorAuthentication` as a whole
- `FormDefaults`, the files disk and the upload limit, how long the session lock holds and waits, the activity log, the saved views and the collaborative drafts
- where the toasts, the bell and the user menu sit

A later call by the panel replaces its earlier one. A plugin that sets one of them after your panel did, or after another plugin did, fails the boot. The error names the panel, the plugin and the setting:

```text
halogen: the admin panel: the midnight-theme plugin: it sets Colors, which the panel sets as well: keep one, by dropping the panel's or by configuring the plugin without its own
```

Your panel settles it. Drop its own call and leave the setting to the plugin, or configure the plugin without its value, through a setter that the plugin offers. On a panel that leaves the colors unset, a theme plugin that sets them boots.

### Settings that only the host sets

A plugin's `Register` takes the panel with all of its setters, so the host could miss a call that weakens security. The boot refuses a plugin that makes one of these calls, whatever the host set:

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

If your plugin needs one of them, name it in the README with what it gives up. The application then decides, and makes the call on its own panel.

## Dashboard widgets [#widgets]

`Panel.Widgets` adds widgets to the panel's home dashboard, after the widgets that the dashboard lists, as Filament's `$panel->widgets()` does. This is how a plugin brings a widget to your dashboard. `widgets.New(w)` sets the widget's options as a dashboard's do, such as `Eager()` or `VisibleFor`. The widget reads no dashboard's filters, so its context's filters are `struct{}`:

::include[../../../go/examples/shop/docs/plugins/reference/widgets/stock_alerts.go#plugins/reference/9]{meta='title="admin/plugins/stock_alerts.go"'}

The home dashboard leaves out each of the panel's widgets whose name its `WithoutPanelWidgets` lists. A widget's name is its type's in kebab case, so the `OutOfStock` widget is `out-of-stock`:

::include[../../../go/examples/shop/docs/plugins/reference/dashboard/dashboard.go#plugins/reference/10]{meta='title="admin/dashboard.go"'}

A dashboard at a slug of its own shows none of the panel's widgets. Without a home dashboard, they appear nowhere. The boot refuses two widgets of one name on the home dashboard, a `WithoutPanelWidgets` on a dashboard at a slug, and one that names a widget that the panel doesn't add:

```text
halogen: the admin panel's home dashboard leaves out the widget out-of-stock, which the panel's Widgets don't add
```

A custom widget's component goes through the same asset module check as the plugin's other components. [Build a dashboard](../widgets/dashboards.md) describes the home dashboard and its grid.

## Startup hook [#boot]

`Boot` runs for each panel that lists the plugin, once that panel's boot check has passed and its plugins have installed. It receives the application's registrar and the panel as its plugins made it, and refuses what the plugin can't run with.

Only one panel's value installs, so a value can't rely on what `Install` kept on it. `app.Env()` and `app.Config()` give every panel's value the deployment's settings. This version of Stock alerts refuses a panel with tenants, since its query counts the whole catalog. It also refuses a threshold below one unit:

::include[../../../go/examples/shop/docs/plugins/reference/boot/stock_alerts.go#plugins/reference/12]{meta='title="admin/plugins/stock_alerts.go"'}

An error stops the startup, and names the panel and the plugin:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the shops panel's stock-alerts plugin: the panel shops has tenants, and Stock alerts counts every store's products
```

The panel's own `OnBoot` functions run after its plugins' boots and read the same `PanelInfo`. Load the data of a user or a request in that request's functions, never at boot.

`halogen.PanelInfo` holds what a plugin checks at boot:

| Field or method | Holds |
|---|---|
| `ID` | The panel's ID, such as `admin` |
| `Path` | Its path, such as `/admin` |
| `Domain` | The only host that it answers on, empty for every host |
| `BrandName` | Its brand's name |
| `Renderer` | Its renderer, whose `ID()` names it, such as `react`, or nil |
| `Locale`, `Locales` | Its default locale, and the locales that it has messages for |
| `HasTenancy()`, `TenantModel` | Whether its users work inside tenants, and the tenants' model's `reflect.Type` |
| `Resources`, `HasResource(slug)` | Its resources, its plugins' among them, and whether it has one of a slug |
| `Plugins`, `HasPlugin(id)` | Its plugins' IDs, and whether it lists one of an ID |

## Adding a plugin

`Plugins` takes values of `halogen.Plugin[U]` for the panel's user type, so the compiler refuses a plugin of another user type. The boot refuses a value that the panel lists twice:

```text
halogen: the admin panel: the stock-alerts plugin (*plugins.StockAlerts) is added twice: add it once
```

The panel's ID is `halogen.NewPanel`'s first argument, so a plugin's `Register` always sees it.

## Routes

`Panel.Routes` mounts routes for guests and users alike. `AuthenticatedRoutes` admits only the signed-in users whom the panel lets in. Both run under the panel's path, through the panel's own session, locale, CSRF, Inertia and Content Security Policy middleware. The routes' names join the panel's prefix, `halogen.admin.`:

::include[../../../go/examples/shop/docs/plugins/reference/routes/panel.go#plugins/reference/14]{meta='title="admin/panel.go"'}

A fixed route answers before a resource's slug. A plugin's routes sit outside the tenant group and identify no tenant, so use a tenant's page for records that a tenant owns. Each handler authorizes its own operation beyond the panel's admission, as Stock alerts' download does with `auth.Authorize`.

## Asset modules

A plugin's components come from its own asset modules, which it adds with `AssetModules` in `Register`. A plugin may carry a module for each renderer that it supports, and custom elements for the rest. A panel loads the plugin's modules for its renderer, and the plugin's custom-element modules only when the plugin has no module for that renderer. One component can then ship as a React component and as a custom element without registering twice. If two modules that a page loads list the same name, the boot fails. [Targets](../extending/asset-modules.md#targets) shows a plugin with both kinds.

## Stylesheets

`AssetModule.Stylesheets` links a module's CSS after the panel's stylesheet, and `Panel.Stylesheet` links CSS of its own after the modules'. The page links each stylesheet's URL once, however many modules list it, and only the stylesheets of the modules that it loads. A plugin compiles its stylesheet on `@halogenhq/core/plugin.css` with the Tailwind CLI, as [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows.

The boot checks a local file, and the page loads it at its content's hash. A URL on another origin needs the policy's `style-src` to allow it, which the plugin adds with `ContentSecurityPolicy(halogen.DirectiveStyleSrc, …)`.

## A plugin of any panel

A plugin that is generic over the user type serves every panel. A panel's users meet the constraint `auth.Authenticatable`. A plugin that needs more of the user names an interface of its own that embeds it:

::include[../../../go/examples/shop/docs/plugins/reference/statuslink/plugin.go#plugins/reference/15]{meta='title="go/plugin.go"'}

The application lists it as `statuslink.New[models.User]()`. A plugin for one user type takes `*halogen.Panel[models.User]` in its `Register` instead.

## Tenants

A resource that a plugin adds to a panel with tenants says which tenant owns its records, or the boot fails:

```text
halogen: the shops panel's catalog-tags plugin's tags resource doesn't say which tenant owns its records: name what holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope
```

A plugin's route identifies no tenant by itself. A plugin that can't serve a panel with tenants refuses it in `Boot` with `HasTenancy`.

## Write events

A plugin listens to the resources' write events with the listeners that its `Install` adds with `Listeners`. A listener that `laravel.ListenAtDispatch` makes runs inside the write's transaction, so its own writes commit or roll back with the record. In a tenant's request, `tenancy.Key` reads the tenant's key from the context. An event names its resource by slug, so a plugin that follows one of the application's resources compares the event's `Resource` with that resource's slug. [Server events](../reference/events.md) lists the events.

## Actions that call a service

A panel may run every action in a transaction, and a plugin can't tell which application does. An action that calls a service, such as a backup's storage or a health check's probe, takes [`WithoutDatabaseTransactions`](../actions/write-an-action.md#call-a-service) in its definition. The transaction would hold a connection and its locks for the length of the call, and on PostgreSQL a query that fails would fail each query after it. Test the action on a panel with `DatabaseTransactions()`, as well as on one without.

## A panel's imports among the runs [#import-runs]

A queued import runs as a workflow, among the application's own runs that `workflow.Runs` lists. `imports.IsRun(run.Attributes)` tells an import's run by its labels. Its retry is the import's **Try again**, which checks whose import it is and that its [files are kept](../deployment/workers.md), so a plugin that lists the runs offers neither a retry nor a cancel of one.

## What the boot checks

| Check | The report names |
|---|---|
| A plugin listed twice, or two with one ID | The plugins and the ID |
| An ID that isn't kebab case | The plugin and the ID |
| An incompatible schema version | The plugin, its bundle's version and this Halogen's |
| A plugin's module without a version, or with another than the plugin's | The plugin and the module |
| A slug that a page or resource shares | Both owners and the slug |
| A setting of one value that the panel or another plugin sets as well | The plugin, the setting and who set it first |
| A security setting that only the host sets | The plugin and the setting |
| A second factor whose ID isn't the provider's own in kebab case | The ID |
| Two widgets of one name, or a `WithoutPanelWidgets` that leaves out no widget of the panel | The widget's name |
| A component that the plugin's loaded modules don't list | The owner, the component and the renderer |
| Two loaded modules that list one name | Both modules and the name |
| A module's embedded file, stylesheet or namespace | The module and the path |
| A resource without tenant ownership | The resource |
| A value that `CheckSettings` refuses | The panel, the plugin and the error |
| A `Boot` method of another signature than `PluginBooter`'s, which the panel couldn't call | The panel and the plugin |
| A problem of what the plugin adds | The plugin, then the problem |

The panel reports every problem of the check at once, joined with `errors.Join`. `Install` and `Boot` run once the check passes, and their errors stop the startup with the panel's and the plugin's names. [Diagnose a failed boot](../reference/boot-errors.md) lists the diagnostics.

## Testing

`halogentest.AssertPluginConforms(t, panel, id, schemas)` checks the plugin of `id` as `panel` lists it, with the value that the test configures:

- The panel boots, as `AssertPanelBoots` checks.
- The plugin's schema version is this Halogen's.
- Its resources' and render hooks' schemas read as the contract describes them.
- The props that the panel sets once on the plugin's components match their schemas in `schemas`.

The test builds the panel with any ID, and with a tenant, or with the application's resources that a plugin generic over them needs.

It runs neither `Install` nor `Boot`, and reads nothing from the public directory. Test a configured value, its branches and its startup on your panel:

- `halogentest.AssertPanelBoots` reports a setting that your panel and the plugin both set.
- `laravel.New` returns the errors of `Install` and of each panel's `Boot`.
- `halogentest.AssertWidgetVisible[W]` finds a plugin's widget on your home dashboard.

[Test server extensions and stores](../testing/extensions.md) covers a plugin module's own tests.

## See also

- How-to: [Build a plugin](build.md)
- How-to: [Package and publish a plugin](publish.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- How-to: [Build a dashboard](../widgets/dashboards.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
