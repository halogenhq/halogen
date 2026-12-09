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

Test plugins, record stores and renderers against the contracts Halogen uses to load and execute them.

Before you start: [Set up tests](set-up.md).

## Check a plugin

`assert_plugin_conforms::<U, P, R>()` checks a [plugin](../extending/build-a-plugin.md) with user model `U` and renderer `R`. The plugin generator writes this test using the host's types.

The assertion builds a panel with the plugin's default config, checks its schema version and asset modules, verifies component registration for the selected renderer or custom elements, and round-trips resource and render-hook schemas. Failures report boot problems or the schema that failed to read back.

Run the check for every supported renderer, including plugins built entirely with [custom elements](../extending/custom-elements.md). It needs no application instance. Keep the host's [panel boot test](smoke-tests.md#check-that-the-panel-boots) too: that checks the plugin with the application's actual configuration.

## Check a record store

Create fixtures for the [record store](../resources/record-stores.md) resolved by the application container:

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

`StoreFixtures::new(&user, keys)` lists all records visible to that user. `search(term, keys)` supplies expected search results; `sort(column)` supplies a sortable column with tied values; `outside(key)` supplies an inaccessible key. Writable stores also need `create(data)` and `update(key, data)` using the row's `FormData`.

Install those records in the service fake first, with at least two sharing a zone in this example. Pass the fixtures to `assert_store_conforms::<S, User>(&app, fixtures(&admin)).await?`, where `S` is the store type.

The assertion checks stable pages of two, totals when supplied, search results, sort order with key tie-breaking, and finding accessible records while excluding the outside key. As capabilities allow, it creates, rejects a stale update as `Stored::Stale`, saves a current-version update, and deletes the fixture record. Missing required fixtures and contract failures identify the failing step.

Test the resource's [pages and writes](resources.md) separately. For a tenant-aware store, run the contract check inside [`scope`](tenancy.md#run-your-own-code-under-a-tenant) and add explicit resource requests across tenant boundaries. `assert_tenant_isolation` requires model storage support and does not accept arbitrary store rows.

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
- `app.js`, `app.css`, `fonts.css` and a parseable Vite manifest in the bundle;
- bundled files and manifest entries for Halogen's and the renderer's shared modules;
- stubs named `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`;
- a `STYLESHEET` path under the declared npm `PACKAGE`.

The stylesheet check validates the package path, without reading the npm package's files. Other failures are collected into one report. Import this assertion explicitly; it is outside the testing prelude.

## Run the conformance suites

Bind the renderer's mount function to `@halogenhq/conformance` in a Vitest file:

- `runCorpus({ mount, lucide })` exercises every shipped schema corpus version, checks the icon package version against `LUCIDE_VERSION`, validates layout declarations, performs fixture interactions and checks expected content.
- `runElements({ mount })` tests each [custom-element kind](../extending/element-contract.md): field controls and changes, column and entry values, widget and render-hook props, and custom-page titles and header actions.

Both use Testing Library queries by role, label and text, and fail on unknown components, console errors or axe accessibility violations. The in-memory DOM cannot measure contrast; cover that in browser tests. The React binding in `packages/react/src/corpus.test.tsx` mounts the same components used by panel pages.

## See also

- Guide: [Build a plugin](../extending/build-a-plugin.md)
- Guide: [Serve records from a store](../resources/record-stores.md)
- Reference: [The renderer contract](../extending/renderer-contract.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
