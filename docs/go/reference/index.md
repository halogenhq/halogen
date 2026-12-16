---
title: Server reference
description: Find the package, database setting or declaration behind a panel's behavior and diagnose type and registration errors.
type: explanation
related:
  - reference/optional-features
  - reference/databases
  - reference/compile-errors
  - concepts/type-safety
prerequisites:
  - concepts/schema-and-renderers
---

Start with the symptom. If a product field won't compile, check the builder's argument type. If the application won't start, read the panel's registration error. If a search finds different products on two machines, compare the connections and their search rules.

## Reference boundaries

Use the component reference for a setting such as [`TextInput.MaxLength`](../forms/text-input.md). To see the exact signature in the module your application uses, run `go doc halogenhq.dev/halogen/form.TextInput` in the application directory, or read the [package documentation](https://pkg.go.dev/halogenhq.dev/halogen).

The [shared schema](../../shared/schema.md) describes what crosses the wire. [Page components and shared props](../../shared/pages.md) lists what the renderer receives on each visit. For the values a list sends back, see [query strings and saved-view state](../../shared/query.md).

## Why it works this way

The compiler knows a field's type. At boot, the panel also knows which resource owns the field and which related resources supply its options. At request time, the panel knows the user and can check access to a particular record.

That distinction helps when you trace a missing field. If the panel starts and only one role lacks the field, check the policy and the response that role receives. [Test forms](../testing/forms.md) shows how to inspect field states directly.

## Guides

- [Develop and check this edition](contributing.md) locates the Go module, both example applications and their checks.

## Reference

- [Server API and package map](server-api.md) lists the packages and what each one declares.
- [Console commands](commands.md) covers the generators and the panel's commands.
- [Optional capabilities](optional-features.md) lists the packages and registrations behind commands, transfers, tests and database connections.
- [Database compatibility and behavior](databases.md) covers driver selection, search indexes, text ordering and concurrent saves.
- [Server events](events.md) gives the write, account and security events and their fields.
- [Route registration and typed URLs](routes.md) names the panel's routes and the helpers that build their URLs.

## Diagnostics

Start with [Diagnose a failed boot](boot-errors.md). Then choose [panel configuration](boot-configuration.md), [resources and tenants](boot-resources.md), [forms](boot-forms.md), [tables and sources](boot-tables.md), [actions](boot-actions.md) or [compiler diagnostics](compile-errors.md), which pairs Go's type errors with their fixes, such as a [mismatched field type](compile-errors.md#a-component-that-doesnt-fit-the-column) or a [missing policy ability](compile-errors.md#a-policy-without-a-method).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Run and develop a panel](../getting-started/development.md)
- Reference: [Flash data, validation and errors](../../shared/flash-and-errors.md)
