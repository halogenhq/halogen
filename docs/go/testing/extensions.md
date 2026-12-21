---
title: Test server extensions and stores
description: Check plugins in any panel, test a plugin module without an application, and check component props, record stores, renderers, themes and icon sets.
type: how-to
related:
  - testing/index
  - extending/publish-a-plugin
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Test an extension against the contract that it implements. A plain Go test checks a plugin in a panel, a record store, a renderer's bundle, a theme or an icon set. Routes, services and stored records need Shop's [`tests.New`](set-up.md). The checks, such as `AssertPluginConforms`, are in [`halogentest`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest).

## Check a plugin

Import Shop's `plugins` package and its panel policy. Build a panel that lists the plugin as `plugins.New()` gives it. Pass `halogentest.AssertPluginConforms` the panel, the plugin's ID and the directory of its components' schemas.

::include[../../../go/examples/shop/docs/testing/extensions/tests/stock_alerts_test.go#testing/extensions/1]{meta='title="tests/stock_alerts_test.go"'}

`go test` runs each package in its own directory, so `os.DirFS` takes the path from the test's package to `resources/js/halogen`. The check boots the panel as `halogentest.AssertPanelBoots` does and finds the plugin by its ID. It compares the plugin's schema version with this Halogen's, and validates its resources' and render hooks' schemas against the contract. Run it with a panel of each renderer that the plugin ships a module for.

It also validates the props that the panel sets once with `Props` on the plugin's components. Each such component that the plugin's asset modules list needs a `<name>.schema.json` in the `fs.FS`, such as `stock-alerts-notice.schema.json` for `StockAlertsNotice`, and one without fails. A failure names the component, its owner, such as a render hook or a resource, the location in the props and the schema's rule.

The check runs neither the plugin's `Install` nor its `Boot`, since `Panel.Check` stops before the panel installs anything. Start the application with `tests.New` to test the settings that they read from the environment and the errors that they return, as [Build a plugin](../../extending/build-a-plugin.md#test-the-plugin) does. Use [a panel boot test](smoke-tests.md#check-that-the-panel-boots) for the values that your panel configures. A hook's `PropsFunc` computes its props on each visit, so read them from a page with `halogentest.AssertRenderHookProps`.

## Check a plugin in a panel of its own ID and tenant

Build the panel yourself when the plugin needs a particular ID, resource or page. Here the maintenance banner, generic over the user type, joins a panel whose ID is `suppliers`, which `NewPanel` serves at `/suppliers`.

::include[../../../go/examples/shop/docs/testing/extensions/tests/suppliers_test.go#testing/extensions/2]{meta='title="tests/suppliers_test.go"'}

The check adds nothing to the panel, so it also takes the one that your application builds, with the value that the application configures. A panel without the plugin fails, naming the plugins that it has.

A panel's ID is a string, so a plugin serves a panel of any ID. Its type argument decides the users. `maintenancebanner.New[U]()` serves the panels of any user type, as [a plugin of any panel](../../extending/build-a-plugin.md#public-routes) shows. Shop's Stock alerts takes a `*halogen.Panel[models.User]` and serves Shop's panels alone.

To check tenant ownership too, add `Tenant[models.Store]()` to the panel and register the resources that the plugin expects. The boot refuses each resource that doesn't say which tenant owns its records, with `TenantOwnershipRelationship` or `WithoutTenantScope`.

## Test a plugin module [#test-a-plugin-crate]

A plugin in a module of its own, as `make:halogen-plugin --module` writes it, is [generic over the application's user](../../extending/publish-a-plugin.md#make-it-generic-over-the-applications-user). Its tests declare a user type of their own in the test package, with the three methods of `auth.Authenticatable`, and build `laravel.Options` without an application.

::include[../../../go/examples/shop/docs/testing/extensions/module/maintenance_banner_test.go#testing/extensions/3]{meta='title="maintenance_banner_test.go"'}

The first test checks that a user of the test's type opens the panel's home. To check the banner itself, assert its props on the response. `ActingAs` sends each request as the user that you pass, so the user type needs no table.

A plugin module imports no database driver, so the options list the drivers that its tests run on. `laraveltest.Env` sets `DATABASE_URL` to SQLite in memory unless the environment names another database. `RefreshDatabase` gives each test a database of its own. The panel's `Register` runs the plugin's `Install`, which adds the banner's migrations and reads its message. Pass `laraveltest.Env` with the plugin's variables to exercise its settings, as the second test does.

A panel with a queued action shows database notifications. Give the test's panel the test kit's own with `DatabaseNotifications(halogentest.FixtureNotifications())`, which keeps any user's by their key, and list `halogentest.FixtureMigrations` in `laravel.Options.Migrations`, which create their table. A queued run's job reads its user again by the user's `ID`, so a test of the run itself declares that field on its user type.

Keep the module's tests on fixtures of their own, since the module imports no application. The CI that the generator writes runs `go test ./...` in the module's `go` directory on SQLite and PostgreSQL. With `--migration`, it runs them on MySQL and MariaDB too. To test the plugin inside an application, use that application's own `tests.New`. [Package and publish a plugin](../../extending/publish-a-plugin.md#test-the-crate) covers the module's layout and its CI.

The plugin directory's check signs in a user of the module's own, which the module exports: see [Check a plugin that needs the application's types](../../extending/publish-a-plugin.md#check-a-plugin-that-needs-the-applications-types).

## Check a custom component's props

Put the `StockStepper` of [custom elements](../../extending/custom-elements.md) on a product form and keep its schema in `resources/js/halogen/stock-stepper.schema.json`. Read the file and pass `halogentest.AssertCustomProps` the component's name, the schema and the props of a page that shows the component.

::include[../../../go/examples/shop/docs/testing/extensions/tests/components_test.go#testing/extensions/4]{meta='title="tests/components_test.go"'}

`start` returns Shop with a panel whose product form holds the stepper and whose asset module lists it. The assertion walks the page's parts that you pass, such as its `resource` and `panel` props. It checks every custom field, column or entry of that name, and every render hook whose props are set once. A page that renders none of them fails too. A step sent as the text `"1"` rather than an integer fails with the owner's location in those parts, the location in the props and the schema's rule.

Generate the component's TypeScript types from the same schema with `json2ts`. Props that a request computes are checked through their pages: `halogentest.AssertRenderHookProps` for a render hook's `PropsFunc`, and `halogentest.CustomWidgetData` for a custom widget's data, each against the schema.

## Check a record store

Give a rate card a `Service`, its key, and the `Zone` that it ships to. `fixtures` builds the `halogentest.StoreFixtures` with three visible services, a search with one match, a sort on the zone and one key outside the user's scope.

::include[../../../go/examples/shop/docs/testing/extensions/tests/rate_cards_test.go#testing/extensions/6]{meta='title="tests/rate_cards_test.go"'}

Fill the shipping service's fake with those cards. Give two the same zone to exercise the key tiebreaker. Call `halogentest.AssertStoreConforms(t, ctx, store, fixtures(admin))` to check pages of two records, totals, search, sorting both ways and lookups by key.

For a writable store, give the fixtures `Create` and `Update` with a `form.FormData` of the record. A store that implements `halogen.StoreVersioner` must refuse an update whose version isn't the record's own: it returns `halogen.Stored` with `Stale` set and the record as it is. A store that implements `halogen.StoreDeleter` then deletes the record that the check wrote.

Pass a context from `halogentest.InTenant` to a store with tenants. `halogentest.AssertStoreTenantIsolation` checks requests across tenants, and reads the store's records past their scope through the `halogentest.StoredRecords` that you give it. [Tenant isolation](tenancy.md) covers those requests.

## Check a renderer

Import the renderer's package and call the assertion in a plain test.

::include[../../../go/examples/shop/docs/testing/extensions/tests/renderer_test.go#testing/extensions/7]{meta='title="tests/renderer_test.go"'}

The check covers the renderer's ID, its schema version, the bundle's files, the Vite manifest, the shared modules' entries, each page's entry, the generator stubs and the stylesheet's path in its npm package. It reads the bundle that the package embeds, never the npm package.

For a theme, [`halogentest.AssertThemeConforms(t, theme, renderer)`](../../extending/themes.md#check-the-theme) checks that its files load under the default Content Security Policy. The stylesheet may set only the tokens and select only the hooks of the [theme contract's version](../../extending/themes.md#the-theme-contract) that the theme targets. Contrast is checked in each mode and density, outside media queries.

For an [icon set](../../panels/branding.md#icon-sets), [`halogentest.AssertIconSetConforms(t, set)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertIconSetConforms) checks the rules that the panel's `Register` checks: an ID in kebab case, each name under it, each drawing of SVG's basic shapes with their geometry and paint attributes, and a drawing for each custom icon that the set gives an alias. It also asks for a custom icon of the set's own for every `IconAlias`, which a published set gives, and names each alias that keeps the renderer's icon.

Use [frontend conformance tests](../../shared/write-a-renderer.md#frontend-conformance) for rendering, custom elements and accessibility.

## See also

- **How-to** [Package and publish a plugin](../../extending/publish-a-plugin.md)
- **How-to** [Build a plugin](../../extending/build-a-plugin.md)
- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Plugin registration and lifecycle](../../extending/build-a-plugin.md#registration)
