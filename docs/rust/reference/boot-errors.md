---
title: Diagnose a failed boot
description: Read the combined boot report and locate the diagnostic catalogue for its area.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Use the panel path and the owner named in the boot report to find the declaration that stopped startup.

## Read the report

A single report can cover several independent problems. Here the admin panel has a route collision and a missing value on Create.

```text
the panel at `/admin` can't boot:
- OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
- OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

Give `CustomerResource` its own slug, such as `customers`. Then check how `OrderResource` supplies `customer_id`. If the user chooses the customer, require the select and keep it available on Create. If the application chooses, supply the value on the server.

Fix each reported problem and boot again. Resolving a collision can let Halogen check declarations it couldn't reach on the first pass.

## Run the check in a test

The installer writes a test for the admin panel. It imports the Laravel Rust testing prelude and passes the value returned by `app::admin::panel()` to `halogen::testing::assert_panel_boots`.

::include[../../../rust/examples/shop/tests/panel_boots.rs#reference/boot-errors/2]{meta='title="tests/panel_boots.rs"'}

The assertion panics with the combined report. Inside an application test it also reads the configured plugin sections, disks and public assets. Call it once for each panel.

## Diagnostic areas

| If the report names | Look under |
|---|---|
| Renderer, asset, plugin, navigation item or locale | [Panel configuration](boot-configuration.md) |
| Slug, relation, nested record or tenant | [Resources and ownership](boot-resources.md) |
| Field, Create value or validation rule | [Forms](boot-forms.md) |
| Column, filter or data source | [Tables](boot-tables.md) |
| Action or shortcut | [Actions and key bindings](boot-actions.md) |
| A Rust trait bound or macro error before startup | [Compiler diagnostics](compile-errors.md) |

## Checks after boot

Run [the doctor](../../test-and-deploy/doctor.md) after migrations to check database tables, selected indexes and storage access. Exercise list and write requests with [smoke tests](../../test-and-deploy/set-up-tests.md#smoke-tests). Use [role-specific requests](../../test-and-deploy/test-resources.md#authorization) for policy decisions and record scopes.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- **Reference** [Testing helpers and assertions](https://docs.rs/halogen/latest/halogen/testing/)
