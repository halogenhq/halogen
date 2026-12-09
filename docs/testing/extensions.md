---
title: Test plugins, stores and renderers
description: Check plugins, record stores and renderers against their contracts and run frontend conformance suites.
type: how-to
related:
  - extending/build-a-plugin
  - resources/record-stores
  - extending/renderer-contract
  - extending/write-a-renderer
prerequisites:
  - extending
---

Hold the code that extends Halogen to the contract the panel relies on, each with one assertion that names every way it falls short.

Before you start: [Set up tests](set-up.md).

## Check a plugin

`assert_plugin_conforms::<U, P, R>()` tests the [plugin](../extending/build-a-plugin.md) `P` on its own, in a panel of its own whose user model is `U` and whose renderer is `R`. `make:halogen-plugin` writes the test in `tests/<plugin>_plugin.rs`, with your user model and your panel's renderer, as `assert_plugin_conforms::<User, ProductReviews, React>()` in a `#[test]` for a plugin of product reviews.

The plugin conforms when:

- it targets this Halogen's schema version, in its `SCHEMA` and in each of its asset modules;
- it boots with its default config section, in a panel that the renderer `R` draws;
- it lists every component that it renders in one of its modules for `R`, or in one of its custom-element modules;
- each of its resources and render hooks gives a schema that survives a round trip through the schema types that renderers are generated from.

Otherwise the test panics with the boot's report of every problem, or with the schema that doesn't read back. A plugin whose components are all [custom elements](../extending/custom-elements.md) uses the shared element contract. Run the contract check for every renderer you support; renderer-specific assets and boot configuration can still differ.

The test needs no application, since the plugin registers with its default config section. In your application, the panel's own [boot check](smoke-tests.md#check-that-the-panel-boots) then reads the plugin's real config section, and fails when it isn't set.

## Check a record store

A [store-backed resource](../resources/record-stores.md) stands on a `RecordStore`, whose list, finds and writes the panel trusts as it trusts a model's queries. `assert_store_conforms::<S, U>(&app, fixtures)` runs the store `S`, as the application's container holds it, through that contract for one user. `StoreFixtures::new(&user, keys)` says which records the store holds for them, and what else to try:

- `search(term, keys)`, the records that a search finds;
- `sort(field)`, a field that two records at least share a value of, by which the store sorts both ways, and by its key where the values tie;
- `outside(key)`, a key of no record the user may see, which the store neither lists nor finds;
- `create(data)` and `update(key, data)`, the form's data that the store creates a record from and writes over one, each a `FormData` of the store's row.

For a shipping API’s rate cards, declare the row and build fixtures from records your test installs in the API fake:

```rust,no_run,test_harness {title="tests/rate_cards.rs"}
use app::models::User;
use halogen::testing::prelude::*;
use serde::Serialize;

#[derive(halogen::Row, Serialize, Clone)]
pub struct RateCard {
    #[row(key)]
    pub service: String,
    pub zone: String,
}

pub fn fixtures(admin: &User) -> StoreFixtures<'_, User, RateCard> {
    StoreFixtures::new(admin, ["dhl-express", "ups-ground", "usps-priority"])
        .search("ground", ["ups-ground"])
        .sort(RateCard::zone)
        .outside("fedex-freight")
}
```

Make at least two fixture rows share a zone. Pass these fixtures to `assert_store_conforms::<S, User>(&app, fixtures(&admin)).await?`, where `S` is your rate-card store. A store that can write also needs the create and update fixtures above.

The assertion reads the store's list over pages of two, in the same order each time, with a total that counts every record when it gives one. It finds each record by its key as it lists it; creates a record and finds it, when the store creates; refuses an update with a version that isn't the record's own as `Stored::Stale`, writing nothing, and saves one with the record's version; and deletes what it created or updated. Each step runs as far as the store's `CAPABILITIES`, `SEARCHABLE` and `SORTABLE` say, and a step that the fixtures leave without what it runs on panics, naming it, as does the first step the store fails.

The resource's pages over the store are tested as any resource's, through `index`, `edit`, `update` and `call_action` (see [Test resource pages and writes](resources.md)). A store that keeps each tenant's records apart reads the request's tenant with `halogen::tenancy::key`, so its `assert_store_conforms` runs inside [`scope`](tenancy.md#run-your-own-code-under-a-tenant), and `assert_tenant_isolation` holds its resource to the tenant as it holds a model's.

## Check a renderer

A [renderer](../extending/renderers.md) lives in a crate that implements `halogen::Renderer`, and that crate tests it against the [renderer contract](../extending/renderer-contract.md) with `assert_renderer_conforms::<R>()`, as `halogen-react` tests `React`:

```rust,no_run,test_harness {title="tests/contract.rs"}
use halogen_react::React;

#[test]
fn the_renderer_keeps_the_contract() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

The assertion passes when the renderer:

- has a plain name as its ID, such as `react`;
- declares this Halogen's schema version as its `SCHEMA`;
- holds `app.js`, `app.css`, `fonts.css` and a Vite `manifest.json` that parses in its bundle;
- holds each shared module of the import map, Halogen's and its own, as a file of the bundle and an entry of its manifest;
- has a generator stub under every name the contract lists: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`;
- names in its `STYLESHEET` a file that its npm `PACKAGE` holds.

Otherwise it panics, listing each breach, so a bundle built without one of its entries fails in the renderer's own tests, long before a panel boots with it. `assert_renderer_conforms` stays out of the prelude, since only a renderer's crate calls it.

## Run the conformance suites

What a renderer draws is checked on the frontend by `@halogenhq/conformance`, which names no framework. A renderer's Vitest file passes its own `mount` to two suites. `runCorpus` also takes `lucide`, the version of the renderer’s icon package, and checks it against the schema’s `LUCIDE_VERSION`:

- `runCorpus` registers a test for each case of the schema corpus that the package ships, a form, an infolist, a list page or a dashboard's widgets that the builders produced, of every schema version the package holds, so a renderer keeps rendering the version before its own. Each test mounts the case, clicks what the case clicks, and fails when the page doesn't show what the case expects, when a component renders as unknown, when anything logs an error, or when axe finds a WCAG 2.2 A or AA violation;
- `runElements` registers a test for each kind of [custom element](../extending/element-contract.md) the panel hosts: a field's label names the element's control and `halogen-change` writes the form's value, a column's and an entry's value show, a widget's and a render hook's props arrive, and a custom page sets its title and shows its header actions.

Both query by role, label and text with Testing Library. `@halogenhq/react` binds them in `src/corpus.test.tsx`, which mounts each scene with the components that the panel's pages render it with.

## See also

- Guide: [Build a plugin](../extending/build-a-plugin.md)
- Guide: [Serve records from a store](../resources/record-stores.md)
- Reference: [The renderer contract](../extending/renderer-contract.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
