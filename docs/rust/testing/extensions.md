---
title: Test server extensions and stores
description: Check plugins in any panel, test a plugin crate on its own, and check component props, record stores, renderers, themes and icon sets.
type: how-to
related:
  - testing/index
  - extending/publish-a-plugin
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Test an extension against the contract that it implements. A plain Rust test checks a plugin's declaration, a renderer's bundle, a theme or an icon set. Routes, services and stored records need a [test application](set-up.md). Import the checks, such as `assert_plugin_conforms`, from `halogen::testing`.

## Check a plugin

Import Shop's `StockAlerts`, its `User` model and `halogen_react::React`. `assert_plugin_conforms` takes the panel's user and the renderer as types, and the plugin as the value that a panel adds.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/1]{meta='title="tests/stock_alerts_plugin.rs"'}

The check adds the plugin to an `Admin` panel of its own, without tenants, whose database notifications are the test kit's `FixtureNotification`, as a queued action needs. It compares the plugin's schema version with this Halogen's, boots the panel with the plugin's default config section, and checks that an asset module lists every component that the plugin renders. It reads each resource's and render hook's schema back as the types that the renderer is generated from. Run it for each renderer that the plugin supports.

A plugin's setters change what it registers. Check each value that your documentation offers, such as `StockAlerts::default().render_hook(RenderHook::SidebarNavStart)`, as well as the default.

With `contract-checks`, the check validates the props that the panel sets once on each component of the plugin's asset modules against its `resources/js/halogen/<name>.schema.json`. It looks under the plugin's `MANIFEST_DIR`, or the directory of the crate that runs the tests, and skips a component without a schema file. A failure names the component, its owner, the JSON pointer and the rule.

The check runs neither the plugin's async `boot` nor its service provider, which need an application. Test those, and a deployment's settings and public files, with [a panel boot test](smoke-tests.md#check-that-the-panel-boots) and a feature test. Props that `props_with` computes on each visit come from a request: check them with the page's `assert_render_hook_props`.

## Check a plugin in a panel of its own ID and tenant

Build the panel yourself when the plugin needs a particular ID, resource or page. Here `Suppliers` implements `PanelId`. The test adds the plugin to a panel at `/suppliers`, with `plugin` or `plugin_with`, and passes the panel to `assert_plugin_conforms_in`.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/2]{meta='title="tests/maintenance_banner.rs"'}

The check adds nothing to the panel, so it also takes the one that your application builds, with the value that the application configures. A panel without the plugin fails:

```text
the panel `suppliers` doesn't add the `maintenance-banner` plugin: add it as the host does, with `.plugin_with(..)`
```

`MaintenanceBanner` implements `Plugin<U, P>` for any `P: PanelId`. Shop's `StockAlerts` implements `Plugin<User>` for `Admin` alone. To check tenant ownership too, add `tenant::<T>()` to the panel and register the resources that the plugin expects. The boot check reports each resource that doesn't say how a tenant owns its records.

## Test a plugin crate

A plugin crate has no application of its own. `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` builds one around the panel that a test passes it, signed into by the panel's users. Enable Laravel Rust's `database-sqlite` feature in the dev-dependencies. `configure` returns the `ApplicationBuilder`, and `create` builds the application for `#[laravel::test(app = create)]`.

A [plugin generic over the user](../../extending/publish-a-plugin.md#make-it-generic-over-the-applications-user) that asks nothing more of it runs on `FixtureUser`. It serializes and deserializes, so a resource whose queued work carries the user runs its jobs with it.

::include[../../../rust/examples/shop/tests/plugin_crate.rs#testing/extensions/3]{meta='title="tests/common/mod.rs"'}

The test checks that Ada opens the dashboard. To check the banner itself, assert its props on the response.

A plugin with a user trait of its own runs on a user type that its tests declare. Rust's orphan rule lets a test implement the plugin's trait for that type, since the type is the test's. Give it what each test needs, such as a colleague who edits and one who only reads, and its denials become tests too:

::include[../../../rust/examples/shop/tests/plugin_crate.rs#testing/extensions/tests-own-user]{meta='title="tests/announcements.rs"'}

Pass a user to `acting_as` on every request. The application's user provider finds nobody by key, so neither a session nor a password signs a user in.

The builder sets the testing environment, a session guard over the panel's users and an in-memory SQLite database that each test migrates afresh. The application registers the panel, which brings the plugin's service providers and their migrations, and migrates the table of the test kit's database notifications. Set another engine's `DATABASE_URL` with `with_env`. Use `plugin_with` to exercise the settings that an application gives the plugin.

A panel with a queued action shows database notifications. Give the test's panel the test kit's own with `.database_notifications::<FixtureNotification>()`, which keeps any user's by their key. They queue no run, since a job reads its user again by key from a table. A test of the run itself derives `halogen::DatabaseNotificationStore` over a model of the tests' users, with that model's table among the tests' migrations.

Keep this test in a target that uses nothing of an application's crate. Laravel Rust collects every `#[laravel::auth::page]` that the test binary links, and refuses to start when no route serves one. An application's email verification page also needs a user type that derives `MustVerifyEmail`, which these users don't. To test the plugin inside an application, use that application's own `app`.

The plugin directory's check signs in a user of the crate's own, which the crate exports: see [Check a plugin that needs the application's types](../../extending/publish-a-plugin.md#check-a-plugin-that-needs-the-applications-types).

## Check a custom component's props

Register `StockStepper` on a product form and keep its schema in `resources/js/halogen/stock-stepper.schema.json`. With `contract-checks` enabled, read the file as text and pass `assert_custom_props` the panel, the component's name and the schema.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/4]{meta='title="tests/components.rs"'}

The assertion checks the props that the panel sets once, on its resources, schema pages and render hooks, a plugin's included. A component that the panel doesn't render fails too. A step sent as the text `"1"` rather than an integer fails with the owner, the JSON pointer and the rule:

```text
the props of `StockStepper` aren't what its schema describes:
- ProductResource, at `/step`: "1" is not of type "integer" (/properties/step/type)
```

Generate the component's TypeScript types from the same schema with `json2ts`. Props that a request computes are checked through their pages: `assert_render_hook_props` against the schema for a render hook's `props_with`, and `widget_data`, which reads a custom widget's data back into its type.

## Check a record store

Derive `halogen::Row` for a rate card and mark `service` as its key. `fixtures` builds the `StoreFixtures` with three visible services, a search with one match, a sort on `zone` and one key outside the user's scope.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/6]{meta='title="tests/rate_cards.rs"'}

Fill the shipping service's fake with those cards. Give two the same zone to exercise the key tiebreaker. Call `assert_store_conforms::<S, User>(&app, fixtures(&admin)).await?` to check pages of two records, totals, search, sorting both ways and lookups by key. Each step runs as far as the store's `CAPABILITIES`, `SEARCHABLE` and `SORTABLE` say.

For a writable store, give the fixtures `create` and `update` with a `FormData` of the row. The store must refuse an update whose version isn't the record's own with `Stored::Stale` and the record as it is, and then delete the record that the check wrote. Run a store with tenants inside its tenant's scope, and test its requests across tenants apart. Model assertions can't read a store's rows.

## Check a renderer

Import the renderer's type and call the assertion in a plain test.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/7]{meta='title="tests/contract.rs"'}

The check covers the renderer's ID, its schema version, the bundle's files, the manifest's entry under `PAGES` for each page component, the shared modules, the generator stubs and the stylesheet's path in its npm package. It never reads the npm package.

For a theme, `assert_theme_conforms::<T, R>()` checks that its files load under the default Content Security Policy. The stylesheet may set only the tokens and select only the hooks of the [theme contract's version](../../extending/themes.md#the-theme-contract) that the theme targets. Contrast is checked in each mode and density, outside media queries.

For an [icon set](../../panels/branding.md#icon-sets), `assert_icon_set_conforms::<S>()` checks the rules that the panel's boot checks: an ID in kebab case, each name under it, each drawing of SVG's basic shapes with their geometry and paint attributes, and a drawing for each custom icon that the set gives a place. It also asks for a custom icon of the set's own for every `IconAlias`, which a published set gives, and names each place that keeps the renderer's icon.

Use [frontend conformance tests](../../shared/write-a-renderer.md#frontend-conformance) for rendering, custom elements and accessibility.

## See also

- **How-to** [Package and publish a plugin](../../extending/publish-a-plugin.md)
- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
