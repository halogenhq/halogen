---
title: Panel and integration boot errors
description: Match a renderer, asset, navigation, feature, language, plugin or panel boot error to the setting that fixes it.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Match the message in your boot report to the setting below. Substitute your panel, resource, path and type names for Shop's. [Types, boot checks and request checks](../concepts/type-safety.md) explains when each check runs.

The panel's `Register` returns every problem that `Panel.Check` finds, joined, and `laravel.New` fails with them, naming the package. Shop without its renderer fails to start with:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has no renderer: set one with Renderer
```

The messages below start at `halogen:`, as `Panel.Check` and `halogentest.AssertPanelBoots` report them. A few checks need the application's configuration, its public directory or its other panels, so `Register` runs them after `Check` passes and stops at the first that fails: the panels' IDs and places, a plugin's `Install`, the files disk, and the files of the asset modules, stylesheets and theme. `AssertPanelBoots` doesn't find those, so start the application to see them.

## The renderer and asset modules

### No renderer

```text
halogen: the admin panel has no renderer: set one with Renderer
```

Pass the panel the renderer's value, as Shop's `Renderer(react.New())` does with `halogenhq.dev/halogen/react`. [Package and register a renderer](../../extending/asset-modules.md#renderer-integration) covers another renderer.

### A renderer ID that cannot name its assets

```text
halogen: the admin panel: the renderer's ID "react/ui" isn't a plain name, such as fixture, which its vendor namespace needs
```

A renderer's `Bundle` returns its `RendererBundle`, whose `ID` also names the vendor namespace that serves its files, `halogen-react` for `react`. Use letters, digits, dashes and underscores, such as `react`.

### A renderer of another schema version

```text
halogen: the admin panel: the renderer react was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

The bundle's `version.json` names the schema version of the `@halogenhq/core` that built it. The React renderer ships in Halogen's own module, so it matches its release. Update any other renderer's module to a release built for `schema.VersionNumber`.

### A renderer's version file that names no version

```text
halogen: the admin panel: the renderer react's version.json isn't {"schema": N}, the schema version that its build writes: rebuild it with the @halogenhq/core of this Halogen
```

Rebuild the renderer, whose build writes the file from core's version, and embed the output unchanged.

### A renderer's bundle lacks a file

```text
halogen: the admin panel: the renderer react's bundle has no app.css: build it, and embed the directory that holds it
```

The bundle needs `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json`, `version.json` and the entry of each shared module, which the message names with its specifier. Build the renderer and embed its whole output, as `go/react` embeds `dist` with `//go:embed all:dist`. A bundle with no files at all reports `the renderer react's bundle has no assets`.

### A renderer that can't render on the server

```text
halogen: the admin panel: the renderer react's bundle has no ssr.js, which SSR renders the pages with: update the renderer, or drop SSR
```

Update to a release of the renderer that ships `ssr.js`. Without `SSR`, the panel sends its shell and [the browser draws the page](../../test-and-deploy/performance.md#server-rendering).

### An asset module for another renderer

```text
halogen: the admin panel's asset module /build/halogen-extensions/extensions.js is written for the renderer vue, but the panel's renderer is react (React): build it for the panel's renderer, or as custom elements
```

Rebuild the module for the panel's renderer and give `halogen.NewAssetModule` that target, `react.New()` or `halogen.RendererID("react")`. Target `halogen.CustomElements{}` for components that work on any renderer. A plugin's module for another renderer isn't an error: the panel leaves it out.

### A renderer ID that isn't a name

```text
halogen: the admin panel: the asset module /build/halogen-extensions/extensions.js is written for the renderer "@halogenhq/react", which isn't a renderer's ID: name it by the ID that the renderer's package gives it
```

Give `halogen.RendererID` the ID of the renderer's bundle, such as `react`, rather than its npm package or its Go import path.

### An asset module of another schema version

```text
halogen: the admin panel's asset module /build/halogen-extensions/extensions.js lists schema version 2, but this Halogen's is version 1: rebuild it with the @halogenhq/core of this Halogen
```

Install the `@halogenhq/core` of the Halogen release that the application requires and rebuild the module. Its `Schema` then lists `schema.VersionNumber`, or leave `Schema` out on your application's module.

### A component no asset module lists

```text
halogen: the admin panel's products resource renders the component StockGauge, which none of the panel's asset modules lists: register it in one, and list it, as in NewAssetModule(renderer, url).Components("StockGauge")
```

Add the name to its module's `Components`. A custom page's component goes in `Pages`, which the message suggests for one. Two loaded modules that list one name fail too, since the browser would register it twice, so keep each name in one module.

### An asset module, stylesheet or theme missing from the public directory

```text
halogen: the admin panel: the asset module /build/halogen-extensions/extensions.js isn't in the public directory, at /srv/shop/public/build/halogen-extensions/extensions.js: build it before the server starts
```

```text
halogen: the admin panel's theme /build/halogen/theme.css isn't in the public directory, at /srv/shop/public/build/halogen/theme.css: build it before the server starts
```

Build the module or compile the theme before the application starts, and deploy the whole build directory. A module's `Stylesheets` fail the same way, naming the stylesheet, and the panel's `Stylesheet` fails with the error of reading its file. A module's path outside the public directory, such as `build/extensions.js` without its leading `/`, fails as soon as `AssetModules` runs, so `Panel.Check` reports it.

### An asset module whose Vite manifest lacks it

```text
halogen: the admin panel: the asset module /build/halogen-extensions/extensions.js has a manifest.json beside it with no entry whose file is extensions.js: build it with the renderer's extensions.vite.config, which writes the module's own manifest beside it
```

The `manifest.json` beside the module belongs to another build that shares its directory, such as the application's own. Build the module into a directory of its own with the renderer's template, as [asset modules](../../extending/asset-modules.md#building-a-module) shows. A file there that isn't a Vite manifest fails with the same advice and says so, as does a manifest that lacks a chunk the entry loads or lists a chunk file that isn't there.

### A stylesheet on an origin the policy refuses

```text
halogen: the admin panel's stylesheet "https://cdn.example.com/print.css" needs a path in the public directory or an origin allowed by style-src
```

[Allow the origin](../../test-and-deploy/security.md#csp) on the panel, as `ContentSecurityPolicy(halogen.DirectiveStyleSrc, "https://cdn.example.com")`, or serve the stylesheet from the public directory.

## Navigation and clusters

A message names an item by the resource it leads to, as `the products resource`, or `the catalog/products resource` in a cluster, or by its label, as `the Reports navigation item`. A page goes by its path or slug, as `the store/settings page`, a dashboard by its slug, and a target that is neither by its type, as `a *halogen.Cluster`. The panel matches an item to its target by the value that it registers, so pass the same `products` to `Resources` and to `navigation.NewResourceItem` or `NavigationParentItem`.

### Shell options that leave no place for navigation

```text
halogen: the admin panel: it has TopNavigation and WithoutTopbar, but the top navigation shows in the topbar
```

```text
halogen: the admin panel: it has TopNavigation and WithoutNavigation: drop one of them
```

```text
halogen: the admin panel: it has WithoutNavigation and WithoutTopbar, which leave its user menu no place: keep one of the sidebar and the topbar
```

Keep the topbar with `TopNavigation`, and keep the sidebar or the topbar for the user menu.

### A navigation item without a URL

```text
halogen: the Reports navigation item leads nowhere: set its URL or URLFunc
```

Give `navigation.NewItem("Reports")` a `URL("/reports")`, or a `URLFunc` that builds it for the member. An item of `navigation.NewResourceItem` or `navigation.NewPageItem` takes its URL from its target, so one that sets a URL as well fails, telling you to remove it.

### A navigation item names an unregistered resource

```text
halogen: a navigation item names the products resource, which the panel doesn't register: add it to the panel
```

Register the destination on this panel, with `Resources`, `Pages`, `CustomPages` or `Dashboards`, and give the item the value that the panel registers.

### Two navigation items name one resource

```text
halogen: two navigation items name the products resource: keep one
```

Remove the duplicate item so the resource has one place in the navigation.

### A navigation item names a cluster's member

```text
halogen: a navigation item names the catalog/products resource, which joins the cluster "Catalog" and shows in its sub-navigation: name the cluster with navigation.NewClusterItem
```

A member of a cluster shows in the cluster's sub-navigation rather than the sidebar, so the sidebar has no item of it to stand in for. Place the cluster with `navigation.NewClusterItem(CatalogCluster)`, or remove the item.

### A cluster's item without a member

```text
halogen: a navigation item names a *halogen.Cluster, which the panel doesn't register: add it to the panel
```

The panel has a cluster once a resource, page or dashboard that it registers joins it with `Cluster`. Register a member, or remove the `navigation.NewClusterItem`.

### An Activity item without the Activity page

The Activity page has no item type of its own. Its item is a `navigation.NewItem` whose `URLFunc` returns `halogen.ActivityURL(ctx)`, and the panel routes the page only with `ActivityLogPage`. Without it, the panel boots, and every request that builds the sidebar fails, since `ActivityURL` finds no route `halogen.admin.activity.index`. Add `ActivityLogPage` after `ActivityLog`, or remove the item. `ActivityLogPage` without `ActivityLog` fails the boot, as [An Activity page without an activity log](#an-activity-page-without-an-activity-log) shows.

### Two Activity items

The Activity page's item is an ordinary item, and the boot doesn't compare items' URLs, so two of them both show. Keep one, with the group and sort that the page belongs at.

### An item is its own parent

```text
halogen: the products resource's item is under itself: nest it under another item
```

Give `ParentItem` or `NavigationParentItem` another parent, or remove it.

### An item's parent is absent

```text
halogen: the products resource's item is under the categories resource's, which the panel doesn't register: add it to the panel
```

Register the parent on this panel, and pass the value that the panel registers.

### An item and its parent have different groups

```text
halogen: the categories resource's item is under the products resource's, which is in another group: give both one NavigationGroup
```

Put the child in its parent's group, on the resource or on the panel's item.

### Navigation nested more than one level

```text
halogen: the products resource's item is under the categories resource's, which is itself under another: nest one level deep
```

Nest children under top-level items alone, since the navigation nests one level.

### A cluster's member under a parent

```text
halogen: the catalog/categories resource joins the admin panel's cluster "Catalog", whose sub-navigation doesn't nest: drop its parent, the products resource
```

A cluster's sub-navigation lists its members side by side, so a clustered resource takes no `NavigationParentItem`. Drop it, or take the resource out of the cluster to nest it in the sidebar.

### A parent in a cluster

```text
halogen: the categories resource's item is under the catalog/products resource's, which joins the cluster "Catalog" and shows in its sub-navigation: nest it under another item
```

The parent shows in the cluster's sub-navigation rather than the sidebar, so the child has no item to nest under. Choose a parent that shows in the sidebar, or let the child join the cluster too, without its parent.

### A cluster's member in a navigation group

```text
halogen: the catalog/products resource joins the admin panel's cluster "Catalog" and the navigation group "Sales": a member of a cluster shows in the cluster's sub-navigation, and the cluster's item takes the group, so give the group to the cluster instead
```

A page or a dashboard reports the same. Move the group to the cluster's own `NavigationGroup`, or remove the member's. A [`halogen.Placement`](../../extending/build-a-plugin.md#placement) passes its group only outside a cluster, so a plugin that files its values with one never reports this, while a value that sets its own `NavigationGroup` does.

### A cluster's member with an active icon

```text
halogen: the catalog/categories resource joins the admin panel's cluster "Catalog", whose sub-navigation keeps its items' icons: drop its NavigationActiveIcon
```

A member's link in the sub-navigation keeps its `NavigationIcon` while its pages are open. Remove the `NavigationActiveIcon`, or take the resource out of the cluster.

### A cluster has an empty label

```text
halogen: the admin panel's cluster at "catalog" has an empty label: give NewCluster a title
```

Give `halogen.NewCluster` a title, which names the cluster's item and breadcrumb unless `NavigationLabel` or `Breadcrumb` sets its own.

### Two clusters share a slug

```text
halogen: the admin panel's clusters "Catalog" and "Sales" share the slug "catalog": give one another
```

Give each cluster its own `Slug`. A slug that isn't kebab case fails too, with one to use instead.

### A nested resource joins a cluster

```text
halogen: the admin panel's order-items resource is nested under a parent's records and joins the cluster "Sales": its pages live under its parent record, so let its parent join the cluster instead
```

Put the cluster on the parent resource, whose record path holds the nested resource.

### A clustered resource lacks its prefix

The boot has no such error. `Cluster` serves the resource's pages under the cluster's slug and gives its URL helpers the prefix, so the products resource in the Catalog cluster lives at `/admin/catalog/products`. Write the resource's own segment in `Slug`, without the cluster's.

### The home dashboard in a cluster

```text
halogen: the admin panel's dashboard at "": a home dashboard cannot join a cluster
```

Give the dashboard a slug of its own in `NewDashboard` to keep it in the cluster, or remove its `Cluster`.

## Features that need another

### An import or a queued export without database notifications

```text
halogen: the admin panel's customers resource: its import tells its user how it went in a database notification: add DatabaseNotifications to the panel
```

```text
halogen: the admin panel's orders resource: its export is queued, or writes a file that doesn't stream, whose link a database notification sends: add DatabaseNotifications to the panel
```

Give the panel `DatabaseNotifications` with its store, as Shop's `DatabaseNotifications(Notifications)` does. An import, a queued export, an export to a format that doesn't stream and a queued action each need it, and a relation manager's fail the same way, naming the manager.

### Multi-factor authentication without a profile

```text
halogen: the admin panel needs a Profile where users manage multi-factor authentication
```

Give the panel a `Profile` page, where members turn their second factors on and off, as Shop's `Profile(ProfilePage())` does.

Passkeys need a domain as well, which the host of `APP_URL` gives them:

```text
halogen: the admin panel's passkeys need an application URL whose host is a domain, such as https://example.com or http://localhost, but APP_URL is "http://127.0.0.1:8000": the value must be a domain and not an IP address
```

Set `APP_URL` to the address that members open, with `localhost` in place of `127.0.0.1` in development.

### Social login without providers

```text
halogen: SocialLogin needs at least one provider
```

Pass `SocialLogin` at least one provider, such as `accounts.NewProvider(social.GitHub)`.

### A social login provider listed twice

```text
halogen: social login provider "github" is listed twice: offer it once
```

List each provider once, so that its name identifies one sign-in button. A provider whose name isn't kebab case fails as well.

### Duplicate second-factor provider IDs

```text
halogen: the admin panel: multi-factor authentication lists the sms provider twice
```

Give each of your providers its own ID and add it once. `app`, `email` and `passkey` belong to the built-in `App`, `Email` and `Passkeys`, so a provider of yours with one of those IDs fails:

```text
halogen: the admin panel's multi-factor authentication provider ID "app" isn't one of its own in kebab case, such as sms: app, email and passkey are the built-in providers'
```

### Social login without a login page

```text
halogen: the admin panel has a social login and no login page, where its buttons show: drop WithoutLogin
```

Keep the panel's login page, where the sign-in buttons show.

### Database notifications that poll too often

```text
halogen: the admin panel's database notifications can't poll more often than every millisecond: give DatabaseNotificationsPollingInterval a longer interval
```

Give `DatabaseNotificationsPollingInterval` a millisecond or more, such as `30 * time.Second`, or turn polling off with `WithoutDatabaseNotificationsPolling`.

### An Activity page without an activity log

```text
halogen: the admin panel: ActivityLogPage needs ActivityLog and an access ability
```

Call `ActivityLog` with the panel's store before `ActivityLogPage`, and pass `ActivityLogPage` the ability that lets a member open the page.

### The global search

```text
halogen: the admin panel: GlobalSearchDebounce must be between zero and five seconds
```

```text
halogen: the admin panel's global search needs a key binding that opens the palette: give GlobalSearchKeyBindings one, such as mod+k
```

Keep `GlobalSearchDebounce` within five seconds, and give `GlobalSearchKeyBindings` at least one binding. A provider of `GlobalSearchProviders` needs a kebab-case ID of its own, and fails in a panel `WithoutGlobalSearch`.

### A retention without its store

```text
halogen: the admin panel: ActivityLogRetention needs ActivityLog and a positive duration
```

Call `ActivityLog` before `ActivityLogRetention`, and `CollaborationDrafts` before `CollaborationDraftRetention`, each with a duration above zero.

### Discussions without database notifications

```text
halogen: the admin panel's discussions notify through its database notifications: add DatabaseNotifications to the panel
```

Add `DatabaseNotifications` beside `Discussions`. A resource or a page with a discussion fails without `Discussions`, which keeps its threads.

### Discussion emails without discussions

```text
halogen: the admin panel's DiscussionMail mails the discussions' notifications: add Discussions to the panel
```

Add `Discussions` with its store beside `DiscussionMail`. The mail also needs a user type with a `MailAddress` method, which the boot checks too.

### A user menu item without a URL

```text
halogen: the admin panel's user menu: the Billing user menu item leads nowhere: set its URL or URLFunc
```

Give `navigation.NewMenuItem("Billing")` a `URL` or a `URLFunc`, or run an action from the menu with `navigation.NewActionMenuItem`.

### Duplicate user menu actions

```text
halogen: the admin panel's user menu has the action refresh-account twice: show it once
```

Place each user menu action once.

## Files and configuration

### A files disk that isn't configured

```text
halogen: the admin panel: the panel's files disk is uploads, which the configuration's Filesystems.Disks doesn't have: add the disk, or name another
```

Add the disk to the application's `Filesystems.Disks`, or point `FilesDisk` at a private disk that exists. Without `FilesDisk`, the panel uses the configuration's default disk. An export's or an import's `FileDisk` is checked the same way, as `the orders resource's export file disk`.

### A public files disk

```text
halogen: the admin panel: the panel's files disk is public, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as local, or allow it with AllowPublicFilesDisk
```

[Keep the files disk private](../../test-and-deploy/workers.md#keep-the-files-disk-private). A local disk that is `Public` and a cloud disk with a `URL` count as public. Use `AllowPublicFilesDisk` only when public downloads are what you want.

### A plugin's config section isn't set

A Go plugin has no configuration section to register. It reads the deployment's settings in its `Install`, and an error there stops the start, naming the plugin. Shop's Stock alerts refuses a threshold of zero:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's stock-alerts plugin: STOCK_ALERTS_THRESHOLD is 0, but a product runs low below a number of units, such as 10
```

Set the variable that the message names, such as `STOCK_ALERTS_THRESHOLD=10`. A plugin whose settings come from code implements `halogen.PluginSettings`, whose `CheckSettings` error joins the boot report as `the admin panel's stock-alerts plugin settings`.

## Languages and time zones

### A locale without messages

```text
halogen: the admin panel: the panel's locale "es" has no messages: add them with Translations("es", ...)
```

Halogen embeds English and Vietnamese. For another [panel language](../../panels/languages.md), supply interface messages with `Translations("es", data)`. The same check applies to languages in the user menu.

### Translations of keys Halogen doesn't have

```text
halogen: the admin panel: the vi translations name messages that Halogen doesn't have: "resources.craeted"
```

Compare the key with the [English catalog](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json). Here the correct spelling is `resources.created`. Supply a flat JSON object of strings.

### An app catalog that misses a locale or a key

```text
halogen: the admin panel: the shop catalog has no vi messages, a locale of the panel: add them with Messages("vi", ...)
```

```text
halogen: the admin panel: the shop catalog's vi messages lack "low_stock"
```

```text
halogen: the admin panel: the shop catalog's vi messages name keys that it doesn't declare: "low_stok"
```

Your application supplies its own labels in English and each language configured with `Locale`, `Locales` or `Translations`. Include every declared key in every language you supply. Correct any misspelt keys.

### A time zone the database lacks

```text
halogen: the admin panel: the panel's time zone: "Asia/Saigon City" isn't a time zone of the IANA database, such as "Asia/Ho_Chi_Minh": unknown time zone Asia/Saigon City
```

Pass `Timezone` a zone of the IANA database, such as `Asia/Ho_Chi_Minh`. Laravel Go embeds the database, so every valid name loads on any server.

### An invalid formatting locale

```text
halogen: the admin panel: the panel's formatting locale: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"
```

Pass `FormattingLocale` a BCP 47 tag such as `vi-VN`. A formatting locale needs no message catalog.

### An invalid currency code

A products form whose first component is `form.NewTextInput(&p.Price).Money("euro")` reports:

```text
halogen: the admin panel's products resource: its form: the form's component 1: the input's currency: "euro" isn't an ISO 4217 currency code of three letters, such as "VND" or "USD"
```

Pass `Money` a three-letter ISO 4217 code, such as `Money("EUR")`. Columns, entries and stats that format money check their code the same way.

## Plugins

### A plugin of another schema version

```text
halogen: the admin panel: the reviews plugin (*reviews.Plugin) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

Require a release of the plugin whose `Schema` returns this Halogen's `schema.VersionNumber`. The panel adds nothing of a plugin that fails the check.

### Two plugins share an ID

```text
halogen: the admin panel: the plugins *reviews.Plugin and *productreviews.Plugin share the ID reviews: give each its own
```

Give each plugin type its own `ID`. Adding one plugin twice fails with `the reviews plugin (*reviews.Plugin) is added twice: add it once`, and an ID that isn't kebab case fails too.

### A plugin that loosens the panel's security

```text
halogen: the admin panel: the reviews plugin: it sets GuestAccess, which only the host may set, since it weakens the panel's security: drop it from the plugin, and let its docs ask the host to call GuestAccess where the host wants it
```

Remove the call from the plugin's `Register`. The application makes it on its own panel if it wants the setting. [Settings that only the host sets](../../extending/build-a-plugin.md#settings-that-only-the-host-sets) lists them.

### A plugin module without a schema declaration

```text
halogen: the admin panel's reviews plugin's asset module reviews/reviews.js doesn't say which schema version its bundle was built for: list it, as in Schema(1)
```

Give each of the plugin's asset modules the `Schema` that its bundle was built for, the same as the plugin's own `Schema`.

### A plugin module with a different schema declaration

```text
halogen: the admin panel's reviews plugin says its bundle was built for schema version 1, but its asset module reviews/reviews.js lists version 2: rebuild the bundle with the @halogenhq/core of this Halogen, and set the plugin's Schema and the module's to its version
```

Rebuild the bundle with the matching core packages, then set the plugin's `Schema` and each module's `Schema` to the version it was built for.

### A component the plugin's modules don't list

```text
halogen: the admin panel's reviews plugin's reviews resource renders the component RatingStars, which none of the plugin's asset modules for the renderer react or for custom elements lists: register it in one, and list it, as in NewAssetModule(renderer, url).Components("RatingStars") or NewAssetModule(halogen.CustomElements{}, url).Components("RatingStars")
```

List the component in the plugin's module for the panel's renderer or in its custom-element module. Once the plugin has a module for the panel's renderer, the panel loads none of its custom-element modules, so the component must be in a renderer module, and the message says so.

## Several panels

### An invalid panel domain

```text
halogen: the admin panel: its domain "https://shop.example.com" isn't a host, such as write.example.com
```

Pass `Domain` a host without a scheme or a path, such as `shop.example.com`.

### Duplicate panel IDs

```text
halogen: two panels have the ID admin: give each its own
```

Give each panel of the application its own ID, the first argument of `halogen.NewPanel`, whatever their user types. An ID must also be kebab case:

```text
halogen: the panel's ID "Admin" isn't in kebab case: use lowercase letters and digits between single dashes, such as admin
```

### Duplicate paths and domains

```text
halogen: the panels admin and wholesale are both at /admin: give each its own path or domain
```

Give the second panel its own `Path`, or mount it on its own `Domain`. A panel is at `/` and its ID unless `Path` sets another.

### An ID set after its pages

The order can't go wrong in Go: `halogen.NewPanel` takes the ID as its first argument, before any page, and no setter changes it.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Group resources in a cluster](../../panels/navigation.md#clusters)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
