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

Match the message in your boot report to the setting below. Substitute your panel, resource, path and type names for Shop's. [Types and boot checks](../concepts/type-safety.md) explains when each check runs.

The panel's provider fails the application's boot with every problem that its checks find, one per line under the panel's path, and `halogen::testing::assert_panel_boots` panics with the same report:

```text
the panel at `/admin` can't boot:
- no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

The messages below are the report's lines.

## The renderer and asset modules

### No renderer

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

Add the renderer's crate and register its type, as Shop's `.renderer::<halogen_react::React>()` does.

### A renderer ID that cannot name its assets

```text
the renderer React's ID `react/ui` isn't a plain name, such as `fixture`, which its vendor namespace needs
```

`Renderer::ID` also names the vendor namespace that serves the renderer's files. Use a plain name such as `react`, without slashes.

### A renderer of another schema version

```text
the renderer `react` (React) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

The bundle's `version.json` names the schema version of the `@halogenhq/core` that built it. Update the renderer's crate with Halogen's, so both read the same schema version.

### A renderer's version file that names no version

```text
the renderer `react` (React)'s `version.json` isn't `{"schema": N}`, the schema version that its build writes: rebuild it with the `@halogenhq/core` of this Halogen
```

Rebuild the renderer, whose build writes the file from core's `VERSION`, and embed the output unchanged.

### A renderer's bundle lacks a file

```text
the renderer `react` (React)'s bundle has no `app.css`: build it, and embed the directory that holds it
```

The bundle needs its script, styles, fonts, Vite manifest, `version.json` and the entry of each shared module. Build the renderer and embed its whole output.

### A renderer that can't render on the server

```text
the renderer `react` (React)'s bundle has no `ssr.js`, which `ssr()` renders the pages with: update the renderer, or drop `ssr()`
```

Update to a release of the renderer that ships `ssr.js`. Without `ssr()`, the panel sends its shell and [the browser draws the page](../../test-and-deploy/performance.md#server-rendering).

### An asset module for another renderer

```text
the asset module `/build/halogen-extensions/extensions.js` is written for the renderer `vue` (Vue), but the panel's renderer is `react` (React): build it for the panel's renderer, as `AssetModule::new(React, url)`, or as custom elements
```

Rebuild the module for the panel's renderer, or target `CustomElements` for components that work on any renderer. The type's name stands in parentheses only when the module names its renderer by its value.

### A renderer ID that isn't a name

```text
the asset module `/build/halogen-extensions/extensions.js` is written for the renderer `@halogenhq/react`, whose ID isn't a plain name, such as `fixture`: name the renderer by its `Renderer::ID`
```

Give `RendererId` the renderer's `ID`, such as `react`, rather than its npm package or its crate.

### An asset module of another schema version

```text
the asset module `/build/halogen-extensions/extensions.js` lists schema version 2, but this Halogen's is version 1: rebuild it with the `@halogenhq/core` of this Halogen
```

Install the `@halogenhq/core` of the Halogen release that the application requires and rebuild the module.

### A component no asset module lists

```text
ProductResource renders the component `StockGauge`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new(R, url).components(["StockGauge"])`
```

Add the name to its module's `.components([..])`. A custom page's component goes in `.pages([..])`.

### An asset module, stylesheet or theme missing from the public directory

```text
the asset module `/build/halogen-extensions/extensions.js` isn't in the public directory, at `/srv/shop/public/build/halogen-extensions/extensions.js`: build it before the server starts
```

```text
the theme `/build/halogen/theme.css` isn't in the public directory, at `/srv/shop/public/build/halogen/theme.css`: compile it before the server starts
```

Build the module or compile the theme before the application starts, and deploy the whole build directory. A local URL stays inside the public directory.

### An asset module whose Vite manifest lacks it

```text
the asset module `/build/halogen-extensions/extensions.js` has a `manifest.json` beside it with no entry whose file is `extensions.js`: build it with the renderer's `extensions.vite.config`, which writes the module's own manifest beside it
```

The `manifest.json` beside the module belongs to another build that shares its directory, such as the application's own. Build the module into a directory of its own with the renderer's template, as [asset modules](../../extending/asset-modules.md#building-a-module) shows. A file there that isn't a Vite manifest fails the same way and says so.

### A stylesheet on an origin the policy refuses

```text
the stylesheet `https://cdn.example.com/print.css` is on an origin that the panel's Content Security Policy doesn't allow: add it with `content_security_policy(Directive::StyleSrc, [..])`
```

[Allow the origin](../../test-and-deploy/security.md#csp) on the panel, as `content_security_policy(Directive::StyleSrc, ["https://cdn.example.com"])`, or serve the stylesheet from the panel's own origin.

## Navigation and clusters

A message names an item that the panel adds with `navigation_item` by its resource's or page's type, as `ProductResource`, or by its label. A resource or a page that declares its own place in the navigation goes by its slug, as `categories` or `catalog/stock-count`.

### Shell options that leave no place for navigation

```text
it has `top_navigation` and `without_topbar`, but the top navigation shows in the topbar
```

```text
it has `top_navigation` and `without_navigation`: drop one of them
```

```text
it has `without_navigation` and `without_topbar`, which leave its user menu no place: keep one of the sidebar and the topbar
```

Keep the topbar with `top_navigation`, and keep the sidebar or the topbar for the user menu.

### A navigation item without a URL

```text
a navigation item has no URL: give it one, as in `NavigationItem::new("Reports").url("/reports")`
```

Give the item `.url("/reports")`, or a resource or page that it leads to.

### A navigation item names an unregistered resource

```text
a navigation item names `ProductResource`, which the panel doesn't register: add it with `resource` or `page`
```

Register the destination on this panel before the item names it.

### Two navigation items name one resource

```text
two navigation items name `ProductResource`: keep one
```

Remove the duplicate item so the resource has one place in the navigation.

### A navigation item names a cluster's member

```text
a navigation item names `ProductResource`, which joins the cluster `CatalogCluster` and shows in its sub-navigation: name the cluster with `NavigationItem::cluster::<CatalogCluster>()`
```

A member of a cluster shows in the cluster's sub-navigation rather than the sidebar, so the sidebar has no item of it to stand in for. Place the cluster's item, or remove the item.

### A cluster's item without a member

```text
a navigation item names the cluster `CatalogCluster`, which none of the panel's resources and pages joins: add one with `cluster = CatalogCluster`
```

Register a resource, page or dashboard that joins the cluster, or remove `NavigationItem::cluster::<CatalogCluster>()`.

### An Activity item without the Activity page

```text
the navigation item `NavigationItem::activity()` leads to the Activity page, which the panel doesn't have: open it with `activity_log_page`
```

Open the page with `activity_log_page(..)` after `activity_log::<S>()`, or remove the item.

### Two Activity items

```text
two navigation items lead to the Activity page: keep one
```

Keep one `NavigationItem::activity()`, with the group and sort that the page belongs at.

### An item is its own parent

```text
the navigation item `ProductResource` is its own parent
```

Give `parent_item` or `navigation_parent_item` another parent, or remove it.

### An item's parent is absent

```text
the parent of the navigation item `ProductResource`, `CategoryResource`, isn't a resource or a page that the panel registers
```

Register the parent resource or page on this panel.

### An item and its parent have different groups

```text
the navigation item `categories` is in another group than its parent `ProductResource`: put it in its parent's group
```

Put the child in its parent's group, on the resource or on the panel's item.

### Navigation nested more than one level

```text
the parent of the navigation item `ProductResource`, `CategoryResource`, is itself under another item: the navigation nests one level
```

Nest children under top-level items alone, since the navigation nests one level.

### A cluster's member under a parent

```text
the navigation item `catalog/stock-count` joins the cluster `CatalogCluster`, whose sub-navigation doesn't nest: leave out its parent `OrderResource`
```

A cluster's sub-navigation lists its members side by side. The macros reject `navigation_parent_item` beside `cluster`, so the boot reports a member whose cluster comes from its configuration or its registration, or a `PanelPage` written by hand. Remove the parent, or take the member out of the cluster.

### A parent in a cluster

```text
the parent of the navigation item `categories`, `ProductResource`, joins the cluster `CatalogCluster` and shows in its sub-navigation: nest the item under another
```

The parent shows in the cluster's sub-navigation rather than the sidebar, so the child has no item to nest under. Choose a parent that shows in the sidebar, or let the child join the cluster too, without its parent.

### A cluster's member in a navigation group

```text
the resource `catalog/products` joins the cluster `CatalogCluster` and the navigation group `Sales`: a member of a cluster shows in the cluster's sub-navigation, and the cluster's item takes the group, so give the group to the cluster instead
```

A page or a dashboard reports the same, as ``the page `StockCountPage` joins the cluster `CatalogCluster` and the navigation group `Sales` in this panel``, whether it declares the group or its registration gives it one. Move the group to the cluster's `navigation_group`, or remove the member's. A page's registration drops a declared group with `without_navigation_group()`. A [`halogen::Placement`](../../extending/build-a-plugin.md#placement) gives no group in a cluster, so a plugin that files its resources and pages with one never reports this.

### A cluster's member with an active icon

```text
the navigation item `catalog/categories` joins the cluster `CatalogCluster`, whose sub-navigation keeps its items' icons: leave out its active icon
```

A member's link in the sub-navigation keeps its icon while its pages are open. The macros reject `navigation_active_icon` beside `cluster`, so the boot reports a member whose cluster comes from its configuration or its registration, or a `PanelPage` written by hand. Remove the active icon, or take the member out of the cluster.

### A cluster has an empty label

```text
the cluster `CatalogCluster` has an empty label: give it a title
```

Give the cluster a title, which names its item and breadcrumb unless `navigation_label` or `breadcrumb` sets its own.

### Two clusters share a slug

```text
the clusters `CatalogCluster` and `SalesCluster` share the slug `catalog`: give one another
```

Give each cluster its own `slug`.

### A nested resource joins a cluster

```text
the resource `order-items` is nested under a parent's records and joins the cluster `SalesCluster`: its pages live under its parent record, so let its parent join the cluster instead
```

Put the cluster on the parent resource, whose record path holds the nested resource.

### A clustered resource lacks its prefix

```text
the resource `products` joins the cluster `CatalogCluster`, whose resources' slugs start with `catalog/`
```

`#[halogen::resource]` gives a clustered resource the prefix. A resource whose slug is written by hand includes the cluster's, as `catalog/products`.

### The home dashboard in a cluster

```text
ShopDashboard is the home dashboard and joins the cluster `CatalogCluster`, but the home dashboard lives at the panel's own path: give it a slug or leave the cluster
```

Give the dashboard a `SLUG` of its own to keep it in the cluster, or remove its `CLUSTER`.

## Features that need another

### An import or a queued export without database notifications

```text
the `customers` resource's import tells its user how it went in a database notification: add `database_notifications` to the panel
```

```text
the `orders` resource's export is queued, or writes an XLSX file, whose link a database notification sends: add `database_notifications` to the panel
```

Give the panel `database_notifications::<S>()` with its store before it offers an import, a queued export or a workbook.

### Multi-factor authentication without a profile

```text
it has multi-factor authentication but no profile, where users turn it on and off: add one with `.profile::<EditProfile>()`
```

Give the panel a profile page, where users turn their second factors on and off.

### Social login without providers

```text
its social login has no providers: pass at least one, such as `Provider::github()`
```

Pass `social_login` at least one provider.

### A social login provider listed twice

```text
its social login offers the provider `github` twice: list each provider once
```

List each provider once, so that its name identifies one sign-in button.

### Duplicate second-factor provider IDs

```text
its multi-factor authentication has two providers with the ID `app`, which the challenge can't tell apart: give each its own
```

Give each second-factor provider its own ID, and add it once.

### Social login without a login page

```text
it has a social login and no login page, where its buttons show: drop `without_login()`
```

Keep the panel's login page, where the sign-in buttons show.

### Database notifications that poll too often

```text
the database notifications can't poll more often than every millisecond
```

Give the polling interval a millisecond or more.

### An Activity page without an activity log

```text
the Activity page lists the panel's activity log: call `activity_log::<S>()` first
```

Register the activity log's store before its page.

### The global search

```text
the global search can't wait more than 5 seconds for the typing to stop
```

```text
the global search needs a key binding that opens the palette
```

Keep the global search's debounce within five seconds, and give it at least one key binding that opens the palette.

### A retention without its store

```text
the retention prunes the panel's activity log: call `activity_log::<S>()` first
```

Register the activity log's or the drafts' store before its retention.

### Discussions without database notifications

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

Register database notifications before discussions.

### Discussion emails without discussions

```text
the discussions' mail sends their notifications: call `discussions::<S>()` first
```

Register discussions before their mail.

### A user menu item without a URL

```text
a user menu item has no URL: give it one, as in `MenuItem::new("Billing").url("/billing")`
```

Give the user menu's link a URL.

### Duplicate user menu actions

```text
the user menu has the action `refresh-account` twice
```

Place each user menu action once.

## Files and configuration

### A files disk that isn't configured

```text
the panel's files disk is `uploads`, which the `filesystems` configuration doesn't have: add the disk, or name another
```

Add the disk to the `filesystems` configuration, or point `files_disk` at a private disk that exists.

### A public files disk

```text
the panel's files disk is `public`, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with `Panel::allow_public_files_disk`
```

[Keep the files disk private](../../test-and-deploy/workers.md#keep-the-files-disk-private). Use `allow_public_files_disk()` only when public downloads are what you want.

### A plugin's config section isn't set

```text
the `reviews` plugin: its config section `ReviewsConfig` isn't set: derive `laravel::config::Section` for it, and discover it from the plugin crate's service provider
```

Derive the framework's configuration section for the plugin's config, and discover it from the plugin's service provider.

## Languages and time zones

### A locale without messages

```text
the panel's locale `es` has no messages: add them with `Panel::translations("es", ..)`
```

Halogen embeds English and Vietnamese. For another [panel language](../../panels/languages.md), supply interface messages with `translations("es", json)`. The same check applies to languages in the user menu.

### Translations of keys Halogen doesn't have

```text
the `vi` translations name messages that Halogen doesn't have: `resources.craeted`
```

Compare the key with the [English catalog](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json). Here the correct spelling is `resources.created`. Supply a flat JSON object of strings.

### An app catalog that misses a locale or a key

```text
the `ShopText` catalog has no `vi` messages, a locale of the panel: add them to its `#[catalog(..)]`
```

```text
the `ShopText` catalog's `vi` messages lack `low_stock`
```

```text
the `ShopText` catalog's `vi` messages name keys that it doesn't declare: `low_stok`
```

Your application supplies its own labels in English and each language configured with `locale`, `locales` or `translations`. Include every declared key in every language you supply. Correct any misspelt keys.

### A time zone the database lacks

```text
the panel's time zone: `Asia/Saigon City` isn't a time zone of the IANA database, such as `Asia/Ho_Chi_Minh`: failed to find time zone `Asia/Saigon City` in time zone database
```

Choose a zone of the IANA database, such as `Asia/Ho_Chi_Minh`.

### An invalid formatting locale

```text
the panel's formatting locale: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"
```

Pass a BCP 47 tag such as `vi-VN`. A formatting locale needs no message catalog.

### An invalid currency code

```text
the currency of the `price` field is an ISO 4217 code, such as "EUR", not "euro"
```

Pass the money builder a three-letter ISO 4217 code, such as `EUR`.

## Plugins

### A plugin of another schema version

```text
the `reviews` plugin (Reviews) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

Require a release of the plugin whose `SCHEMA` is this Halogen's schema version.

### Two plugins share an ID

```text
the plugins Reviews and ProductReviews share the ID `reviews`: give each its own
```

Register each plugin once, and give each plugin type its own `Plugin::ID`.

### A plugin that loosens the panel's security

```text
the `reviews` plugin: it sets `guest_access`, which only the host may set, since it weakens the panel's security: drop it from the plugin, and let its docs ask the host to call `guest_access()` where the host wants it
```

Remove the call from the plugin's `register`. The application makes it on its own panel if it wants the setting. [Settings that only the host sets](../../extending/build-a-plugin.md#settings-that-only-the-host-sets) lists them.

### A plugin module without a schema declaration

```text
the `reviews` plugin's asset module `/build/reviews.js` doesn't say which schema version its bundle was built for: list it, as in `.schema(1)`
```

Declare the schema version that the module's bundle was built for, as `.schema(halogen::schema::VERSION)`.

### A plugin module with a different schema declaration

```text
the `reviews` plugin says its bundle was built for schema version 1, but its asset module `/build/reviews.js` lists version 2: rebuild the bundle with the `@halogenhq/core` of this Halogen, and set the plugin's `SCHEMA` and the module's `schema` to its version
```

Rebuild the bundle with the matching core packages, then set the plugin's `SCHEMA` and each module's `schema` to the version it was built for.

### A component the plugin's modules don't list

```text
the `reviews` plugin's ProductResource renders the component `RatingStars`, which none of the plugin's asset modules for the renderer `react` or for custom elements lists: register it in one, and list it, as in `AssetModule::new(React, url).components(["RatingStars"])` or `AssetModule::new(CustomElements, url).components(["RatingStars"])`
```

List the component in the plugin's module for the panel's renderer or in its custom-element module.

## Several panels

### An invalid panel domain

```text
its domain `https://shop.example.com` isn't a host, such as `write.example.com`
```

Pass `domain` a host without a scheme or a path, such as `shop.example.com`.

### Duplicate panel IDs

```text
two panels of the users `User` have the ID `admin`: give each its own with `.id::<W>()`
```

Give each panel of one user model its own panel ID type.

### Duplicate paths and domains

```text
the panels `admin` and `wholesale` are both at `/admin`: give each its own path or domain
```

Give the second panel its own path, or mount it on its own domain.

### An ID set after its pages

```text
`.id::<Wholesale>()` comes right after `Panel::new`, but its pages came before it, bound to the panel `admin`: call `.id` first
```

Set the panel's ID right after `Panel::new`, before any page.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Group resources in a cluster](../../panels/navigation.md#clusters)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
