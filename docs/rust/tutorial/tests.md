---
title: Test the shop
description: Check the tutorial workflow with panel boot, five resource smoke tests, shipping assertions and per-role schema snapshots.
type: tutorial
related:
  - test-and-deploy
  - test-and-deploy/set-up-tests
  - test-and-deploy/test-actions
prerequisites:
  - tutorial/dashboard
---

Test the five resources you built and the shipping decisions the team relies on. Check the response a staff member sees and the order the server saves.

![The orders list covered by the shipping tests and schema snapshots.](../../../art/orders-light.webp)

## Before you start

Finish [Build the shop's dashboard](dashboard.md). Use the Laravel Rust [test setup](https://laravel.com/rust/docs/0.x/testing) with `refresh_database()` and a disposable test connection. For PostgreSQL or MySQL, give the test account permission to create isolated databases.

## The registered panel passes its boot check

Start with the installer's `panel_boots` test. The test application supplies the configuration and `app::admin::panel()` builds the panel under test.

::include[../../../rust/examples/shop/tests/panel_boots.rs#tutorial/tests/1]{meta='title="tests/panel_boots.rs"'}

Run `cargo test --test panel_boots`. Fix any declaration the boot check flags. For example, the category tree needs the category resource registered so it can scope its choices. You'll check database indexes separately in [Deploy the shop](ship.md).

## Each built resource has request coverage

Import your resources and models from `app`. Give `assert_resource_smoke` an admin, the users who face denials and a factory callback for a fresh record.

::include[../../../rust/examples/shop/docs/tutorial/tests/samples/tests.rs#tutorial/tests/2]{meta='title="tests/smoke.rs"'}

Run `cargo test --test smoke`. The [smoke tests](../../test-and-deploy/set-up-tests.md#smoke-tests) exercise the admin's workflow, including the category modals. They check staff denials for catalog writes and for deleting customers or orders.

The item test passes an empty list of denied users. Both roles can maintain lines. The helper follows the policy's answers, so write separate assertions for business rules you want to hold even if the policy changes.

## Shipping checks persistence and refusal

Call both [shipping actions](../../test-and-deploy/test-actions.md) as staff. Pass order numbers as route keys and use the database IDs when reading back the records.

::include[../../../rust/examples/shop/tests/mark_as_shipped.rs#tutorial/tests/3]{meta='title="tests/mark_as_shipped.rs"'}

Run `cargo test --test mark_as_shipped`. The first test ships an order that the factory makes and follows the redirect to the toast that names its number. It then reloads the order and checks both the status and the shipment time.

The second expects a forbidden response for a delivered order. The third submits one pending and one delivered order. It checks the warning **Mark as shipped: done for 1, skipped 1.** and reloads the pending order to verify it shipped.

## Snapshots preserve each role's schema

Pass the user and the matching `Role` to `assert_schema_snapshot`. The role identifies the file to compare.

::include[../../../rust/examples/shop/tests/schema_snapshots.rs#tutorial/tests/4]{meta='title="tests/schema_snapshots.rs"'}

Run `cargo test --test schema_snapshots`. A missing or changed snapshot makes the assertion write the file and fail. Review `tests/snapshots/orders.admin.json` and `tests/snapshots/orders.staff.json`. Rerun the tests once the files reflect the intended form, table and actions.

Identical schemas can still lead to different delete decisions on a record. Keep the request checks and run `cargo test` for the full application.

The [finished Shop](../getting-started/example-apps.md) also runs shared cases from `conformance/http/smoke` through [the test kit](https://docs.rs/halogen/latest/halogen/testing/). Your five tests use the tutorial resources directly.

## What you built

- A boot check for the panel's declarations.
- Five resource tests covering admin workflows and staff denials.
- Shipping tests for success, refusal and a mixed selection.
- An order schema snapshot for each role.

## Next

[Deploy the shop](ship.md)
