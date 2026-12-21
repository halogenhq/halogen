---
title: Server reference
description: Find a Go package, command, environment variable or diagnostic and trace a panel setting from registration to the request.
type: explanation
related:
  - reference/server-api
  - reference/configuration
  - reference/boot-errors
  - reference/compile-errors
prerequisites:
  - getting-started/how-it-works
---

When a panel behaves differently on two machines, start with [configuration and environment](configuration.md). When a declaration fails, use the stage that reported it to find the relevant check.

## Reference boundaries

The [package map](server-api.md) identifies the Go type behind a declaration. For a method's effect, open its component page, such as [TextInput](../../forms/text-input.md). For the signature your application builds against, run `go doc halogenhq.dev/halogen/form.TextInput` in its module or consult the [package documentation](https://pkg.go.dev/halogenhq.dev/halogen).

Follow a value across the network in the [schema](../../shared/schema.md), [page props](../../shared/pages.md) and [list query](../../shared/records.md#query) references.

## Why it works this way

Go checks the type of a field pointer. When the panel registers, it can resolve that pointer to a column and check the resources that supply relationship options. When a request arrives, the policy can decide what its user may see and change.

For a field missing only for staff, compare the responses for staff and an admin. [Test forms](../testing/forms.md) shows how to inspect the field state for each user.

## Guides

[Develop and check a contribution](../../shared/contributing.md#develop) locates the Go module, the example applications and the checks for each.

## Reference

| To find | Read |
|---|---|
| The package that owns a builder | [Server API and package map](server-api.md) |
| Generator arguments and inspection flags | [Console commands](commands.md) |
| Deployment settings, assistant credentials and plugin settings | [Configuration and environment](configuration.md) |
| Drivers, packages and build tags to include | [Optional capabilities](optional-features.md) |
| Search indexes, text ordering and concurrent saves | [Database compatibility and behavior](databases.md) |
| What a write or account change dispatches | [Server events](events.md) |
| Route names and URL helpers | [Route registration and typed URLs](../../resources/labels-and-urls.md#routes) |
| The equivalent of a Filament declaration | [Filament map](filament-map.md) |

## Diagnostics

For a compiler error, look up the [field type](compile-errors.md#a-component-that-doesnt-fit-the-column) or [policy ability](compile-errors.md#a-policy-without-a-method) in the diagnostic.

If `laravel.New` returns a registration error, [diagnose the boot failure](boot-errors.md) by area. Check [panel settings](boot-configuration.md), [resources and tenants](boot-resources.md), [forms](boot-forms.md), [tables](boot-tables.md) or [actions](boot-actions.md).

## See also

- [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety) explains when Halogen can detect a problem.
- [Run and develop a panel](../../getting-started/installation.md#development) covers the local workflow.
- [Flash data, validation and errors](../../shared/routes.md#flash-and-errors) describes the response to a failed request.
