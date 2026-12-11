---
title: Test server extensions and stores
description: Check plugin declarations, component props and record-store behavior against their contracts.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Check the contracts your server extensions implement before testing their domain behavior. Set up [feature tests](set-up.md) and register the extension.

## Check a plugin

`assert_plugin_conforms::<U, P, R>()` builds a panel with the plugin and its default configuration. It checks schema versions, supported asset modules, listed components and schema round-trips. Run it for each supported renderer; it needs no application. Keep a separate application boot test for real configuration.

## Check a custom component's props

With `contract-checks`, `assert_custom_props(&panel, component, schema)` validates serialized static props against the component’s `.schema.json`. It visits resources, schema pages and render hooks, including plugins. Failures name the location, JSON pointer and rule; an unused component also fails.

Request-computed hook props, custom page props and widget content are outside this static check. Test those through the supplying endpoint. Generate TypeScript from the same schema with `json2ts`.

```rust,no_run,test_harness {title="tests/components.rs"}
use halogen::testing::assert_custom_props;

#[test]
fn the_stock_stepper_receives_what_its_schema_describes() {
    let schema = std::fs::read_to_string("resources/js/halogen/stock-stepper.schema.json")
        .expect("the stepper's schema");
    assert_custom_props(&app::admin::panel(), "StockStepper", &schema);
}
```

```text
the props of `StockStepper` aren't what its schema describes:
- ProductResource, at `/step`: "1" is not of type "integer" (/properties/step/type)
```

## Check a record store

Build `StoreFixtures` with visible keys, search results, a tied sort and an unreachable key. Writable stores also need create and update data. Populate the service fake before calling `assert_store_conforms::<S, User>(&app, fixtures).await?`.

The assertion checks stable pages of two, totals, search, key tiebreaks, reachable records and supported writes. Writable stores must refuse stale versions as `Stored::Stale`. Run tenant-aware stores inside scope and add cross-tenant resource requests; model-based isolation assertions cannot inspect store rows.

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

## Check a renderer

Renderer authors can call `assert_renderer_conforms::<R>()` by explicit import. It checks the ID, schema version, bundle files, manifest, shared modules, generator stubs and stylesheet package path. The package path check does not read npm files.

Frontend drawing and element behavior belong to the [shared conformance guide](../../shared/frontend-conformance.md), which covers corpus, element, accessibility and browser checks.

```rust,no_run,test_harness {title="tests/contract.rs"}
use halogen_react::React;

#[test]
fn the_renderer_keeps_the_contract() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
