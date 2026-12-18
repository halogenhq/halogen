---
title: Test server extensions and stores
description: Check plugins in any panel, test a plugin crate on its own, and check component props, record stores, renderers, themes and icon sets.
type: how-to
related:
  - testing/index
  - plugins/publish
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Start with the contract your extension implements. A plain Rust test can check a plugin declaration, a renderer bundle, a theme or an icon set. Use a [test application](set-up.md) for routes, services and stored records. Import the checks, such as `assert_plugin_conforms`, from `halogen::testing`.

## Check a plugin

Import Shop's `StockAlerts`, its `User` model and `halogen_react::React`. `assert_plugin_conforms` takes the panel's user and the renderer as types, and the plugin as the value that a panel adds.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/1]{meta='title="tests/stock_alerts_plugin.rs"'}

The helper adds the plugin to an Admin panel without tenants. It checks schema versions, asset registrations and panel boot. It also reads resource and render hook schemas back into the types the renderer expects. Run it for each supported renderer.

A plugin's setters change what it registers. Check each value that your documentation offers, such as `StockAlerts::default().render_hook(RenderHook::SidebarNavStart)`, as well as the default.

With `contract-checks`, the helper validates static component props against `resources/js/halogen/<name>.schema.json`. It looks in the plugin's `MANIFEST_DIR`, or in the crate running the tests. A failure identifies the component, owner, JSON path and rule.

The plugin's config section has its defaults here. Use [a panel boot test](smoke-tests.md#check-that-the-panel-boots) for the settings of a deployment and for public files. Exercise async `boot` and the plugin's service provider in an application. Read `props_with` results from the page's `renderHookProps`.

## Check a plugin in a panel of its own ID and tenant

Build the panel yourself when the plugin relies on a particular ID, resource or page. Here `Suppliers` implements `PanelId`. The test adds the plugin to a panel at `/suppliers`, with `plugin` or `plugin_with`, and passes the panel to `assert_plugin_conforms_in`.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/2]{meta='title="tests/maintenance_banner.rs"'}

The helper adds nothing to the panel, so it also takes one that your application builds, with the value that the application configures. A panel without the plugin fails:

```text
the panel `suppliers` doesn't add the `maintenance-banner` plugin: add it as the host does, with `.plugin_with(..)`
```

`MaintenanceBanner` accepts any `P: PanelId`. Shop's `StockAlerts` implements `Plugin<User>` for Admin alone. To check tenant ownership too, add `tenant::<T>()` and register the resources the plugin expects. The boot check reports resources without ownership.

## Test a plugin crate

A plugin crate has no application of its own. `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` builds one around the panel that a test passes it, signed into by the panel's users. Enable Laravel for Rust's `database-sqlite` feature in development dependencies. `configure` returns the `ApplicationBuilder`, and `create` builds the application for `#[laravel::test(app = create)]`.

A [plugin generic over the user](../plugins/publish.md#make-it-generic-over-the-applications-user) that asks nothing more of it runs on `FixtureUser`, which serializes and deserializes, so a resource whose queued work carries the user runs its jobs with it:

::include[../../../rust/examples/shop/tests/plugin_crate.rs#testing/extensions/3]{meta='title="tests/common/mod.rs"'}

The test checks that Ada can open the dashboard. To verify the banner itself, assert its props on the response.

A plugin with a user trait of its own runs on a user type that its tests declare. Rust's orphan rule lets a test implement the plugin's trait for that type, since the type is the test's. Give it what each test needs, such as a colleague who edits and one who only reads, and its denials become tests too:

::include[../../../rust/examples/shop/tests/plugin_crate.rs#testing/extensions/tests-own-user]{meta='title="tests/announcements.rs"'}

Pass a user to `acting_as` on every request. The application's provider looks no user up by key, so a session can't sign one in, and neither can a password.

The builder sets up testing, a session guard and an isolated in-memory database. The application registers the plugin's service provider with the panel, its migrations included, and migrates the table of the test kit's database notifications. Override `DATABASE_URL` with `with_env` for another engine. Use `plugin_with` to exercise application settings.

A panel with a queued action shows database notifications. Give the test's panel the test kit's own with `.database_notifications::<FixtureNotification>()`, which keeps any user's by their key. They queue no run, since a job reads its user again by key from a table. A test of the run itself derives `halogen::DatabaseNotificationStore` over a model of the tests' users, with that model's table among the tests' migrations.

Keep this test in a target that uses nothing of an application's crate. Laravel for Rust collects every `#[laravel::auth::page]` that the test binary links, and refuses to start when no route serves one. An application's email verification page also needs a user type that derives `MustVerifyEmail`, which these users don't. To test the plugin inside an application, use that application's own `app`.

The plugin directory's check signs in a user of the crate's own, which the crate exports: see [Check a plugin that needs the application's types](../plugins/publish.md#check-a-plugin-that-needs-the-applications-types).

## Check a custom component's props

Register `StockStepper` on a product form and put its schema in the indicated file. With `contract-checks` enabled, read the file as text and pass the panel, component name and schema to `assert_custom_props`.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/4]{meta='title="tests/components.rs"'}

The assertion checks static props on resources, schema pages and render hooks, including plugin contributions. An unused component fails too. Passing a string for an integer step produces this diagnostic.

```text
the props of `StockStepper` aren't what its schema describes:
- ProductResource, at `/step`: "1" is not of type "integer" (/properties/step/type)
```

Generate the component's TypeScript types from the same schema with `json2ts`. Test request-dependent props, custom pages and widget content through their endpoints.

## Check a record store

Derive `halogen::Row` for a rate card and mark `service` as its key. The `fixtures` function builds `StoreFixtures` with three visible services, a search with one match, a sort on `zone` and one inaccessible key.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/6]{meta='title="tests/rate_cards.rs"'}

Populate the service fake with those rows. Give two the same zone to exercise the key tiebreaker. Call `assert_store_conforms::<S, User>(&app, fixtures(&admin)).await?` to check two-row pages, totals, search, sorting and direct lookups.

For a writable store, supply create and update data. Expect `Stored::Stale` for a stale version. Run tenant stores inside their scope and test cross-tenant requests separately. Model assertions can't inspect store rows.

## Check a renderer

Import the renderer type and call the assertion in a plain test.

::include[../../../rust/examples/shop/docs/testing/tests/samples/extensions.rs#testing/extensions/7]{meta='title="tests/contract.rs"'}

The check covers the renderer ID, schema version, bundle, manifest, shared modules, generator stubs and stylesheet package path. It doesn't read the npm package. For a theme, `assert_theme_conforms::<T, R>()` checks that its files load under the default Content Security Policy. The stylesheet may set only the tokens and select only the hooks of the [theme contract's version](../../shared/themes.md#the-contracts-version) that the theme targets. Contrast is checked in each mode and density, outside media queries.

For an [icon set](../panels/icons.md#icon-sets), `assert_icon_set_conforms::<S>()` checks the rules that the panel's boot checks: an ID in kebab case, each name under it, each drawing of SVG's basic shapes with their geometry and paint attributes, and a drawing for each custom icon that the set gives a place. It also asks for a custom icon of the set's own for every `IconAlias`, which a published set gives, and names each place that keeps the renderer's icon.

Use [frontend conformance tests](../../shared/frontend-conformance.md) for rendering, custom elements and accessibility.

## See also

- **How-to** [Package and publish a plugin](../plugins/publish.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
