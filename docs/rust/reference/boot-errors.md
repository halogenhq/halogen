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

A failed boot reports declaration problems together, before the panel serves requests. Start with the named owner and message, then use the area catalogue to repair its configuration.

## Read the report

```text
the panel at `/admin` can't boot:
- OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
- OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

The report starts with the panel path. Each bullet identifies a declaration and its rejected combination. Fix all listed problems and boot again; one declaration can expose another check after its first problem is resolved.

## Run the check in a test

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

`assert_panel_boots` panics with the combined report. In an application test it checks configured assets, plugin sections and disks as well as declarations. Run it for every panel. It does not inspect database tables: use the doctor after migrations.

## Diagnostic areas

| Area | Catalogue |
|---|---|
| Panel and integration boot errors | [Panel and integration boot errors](boot-configuration.md) |
| Resource, relationship and tenancy boot errors | [Resource, relationship and tenancy boot errors](boot-resources.md) |
| Form boot errors | [Form boot errors](boot-forms.md) |
| Table and data-source boot errors | [Table and data-source boot errors](boot-tables.md) |
| Action and key-binding boot errors | [Action and key-binding boot errors](boot-actions.md) |
| Compiler diagnostics | [Compiler diagnostics](compile-errors.md) |

## Checks after boot

Use [resource smoke tests](../testing/smoke-tests.md) for ordinary page and write paths. Run [the doctor](../deployment/doctor.md) for database schema, selected indexes and storage access. Test user-specific policy and query boundaries through requests; declarations alone cannot establish those outcomes.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
