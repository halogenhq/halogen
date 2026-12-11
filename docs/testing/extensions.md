---
title: Test plugins, stores and renderers
description: Check plugins, custom components' props, record stores and renderers against their contracts and run frontend conformance suites.
type: how-to
related:
  - extending/build-a-plugin
  - resources/record-stores
  - extending/renderer-contract
  - extending/write-a-renderer
prerequisites:
  - extending
---

Test the plugins, custom components, record stores and renderers of your application against the contracts that Halogen loads and runs them by.

Before you start: [Set up tests](set-up.md).

## Check a plugin

`assert_plugin_conforms::<U, P, R>()` checks a [plugin](../extending/build-a-plugin.md) with the user model `U` and the renderer `R`. The plugin generator writes this test with your application's types.

The assertion builds a panel with the plugin and its default config section. It checks the plugin's schema version and its asset modules' versions, that one of its asset modules for `R` or for custom elements lists each component it renders, and that the schema of each of its resources and render hooks reads back as the schema types. A failure reports the boot's problems or the schema that didn't read back.

Run the check for every renderer the plugin supports, including a plugin built entirely with [custom elements](../extending/custom-elements.md). It needs no application. Keep your [panel boot test](smoke-tests.md#check-that-the-panel-boots) too: that one checks the plugin with the application's own configuration.

## Check a custom component's props

A custom field, column or entry, or a render hook's component, describes its `Props` in a `<name>.schema.json` beside the component, from which `json2ts` writes the component's TypeScript. `assert_custom_props(&panel, component, schema)` holds the Rust side to that file: it validates the props that the panel gives each `component`, as they serialize, against the schema's JSON Schema.

```rust,no_run,test_harness {title="tests/components.rs"}
use halogen::testing::assert_custom_props;

#[test]
fn the_stock_stepper_receives_what_its_schema_describes() {
    let schema = std::fs::read_to_string("resources/js/halogen/stock-stepper.schema.json")
        .expect("the stepper's schema");
    assert_custom_props(&app::admin::panel(), "StockStepper", &schema);
}
```

The assertion reads every resource, schema page and render hook of the panel, with its plugins registered as `assert_panel_boots` registers them, and checks each place that renders the component. A failure names the place, the JSON pointer and the rule:

```text
the props of `StockStepper` aren't what its schema describes:
- ProductResource, at `/step`: "1" is not of type "integer" (/properties/step/type)
```

A prop renamed in Rust while its schema keeps the old name fails, as does a component that the panel doesn't render. The check covers props set once, as a field's, column's or entry's `new` and a render hook's `props(..)` set them. Props that each request computes, a render hook's `props_with(..)`, a widget's content and a custom page's props, aren't part of the panel and stay outside it. The assertion needs `halogen`'s `contract-checks` feature, which `halogen:install` enables in your development dependencies.

## Check a record store

Create fixtures for the [record store](../resources/record-stores.md) that the application container resolves:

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

`StoreFixtures::new(&user, keys)` lists every record that the user sees. `search(term, keys)` gives the results a search finds, `sort(column)` a sortable column with tied values, and `outside(key)` a key the user can't reach. A writable store also needs `create(data)` and `update(key, data)`, with the row's `FormData`.

Put those records in the service fake first, with at least two that share a zone in this example. Pass the fixtures to `assert_store_conforms::<S, User>(&app, fixtures(&admin)).await?`, where `S` is the store's type.

The assertion checks stable pages of two, the totals when the store gives them, search results, the sort order with the key breaking ties, and that a reachable record is found while the outside key isn't. As the store's capabilities allow, it creates a record, refuses a stale update as `Stored::Stale`, saves an update of the current version and deletes the fixture's record. A missing fixture and a broken contract each name the step that failed.

Test the resource's [pages and writes](resources.md) on their own. For a store with tenants, run the contract check inside [`scope`](tenancy.md#run-your-own-code-under-a-tenant) and add resource requests across the tenants' boundary. `assert_tenant_isolation` needs a model's storage and doesn't take a store's rows.

## Check a renderer

```rust,no_run,test_harness {title="tests/contract.rs"}
use halogen_react::React;

#[test]
fn the_renderer_keeps_the_contract() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

Call `assert_renderer_conforms::<R>()` from the [renderer crate](../extending/renderers.md). It checks the [renderer contract](../extending/renderer-contract.md):

- a plain renderer ID and the current schema version;
- `app.js`, `app.css`, `fonts.css` and a Vite manifest that parses, in the bundle;
- the bundle's files and manifest entries for Halogen's and the renderer's shared modules;
- the stubs `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`;
- a `STYLESHEET` path under the npm `PACKAGE` it declares.

The stylesheet check validates the package path without reading the npm package's files. The other failures come together in one report. Import this assertion by its path: the testing prelude leaves it out.

## Run the conformance suites

Bind the renderer's mount function to `@halogenhq/conformance` in a Vitest file:

- `runCorpus({ mount, lucide })` draws every shipped version of the schema corpus, checks the icon package's version against `LUCIDE_VERSION`, validates the layouts' declarations, runs the fixtures' interactions and checks the content they expect.
- `runElements({ mount })` tests each [kind of custom element](../extending/element-contract.md): a field's control and its changes, a column's and an entry's values, a widget's and a render hook's props, and a custom page's title and header actions.

Both query by role, label and text with Testing Library, and fail on an unknown component, a console error or an axe accessibility violation. The in-memory DOM can't measure contrast, so cover that in [browser tests](browser-tests.md). The React binding in `packages/react/src/corpus.test.tsx` mounts the components that the panel's pages use.

## See also

- Guide: [Build a plugin](../extending/build-a-plugin.md)
- Guide: [Serve records from a store](../resources/record-stores.md)
- Reference: [The renderer contract](../extending/renderer-contract.md)
- Reference: [halogen::testing](reference.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
