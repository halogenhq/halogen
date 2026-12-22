---
title: Reference
description: Look up a command, setting, event, diagnostic or package API.
type: reference
related:
  - shared/glossary
  - shared/schema
  - shared/support-policy
  - shared/contributing
---

| To find | Open |
|---|---|
| Generator arguments, stub paths and maintenance flags | [Commands](commands.md) |
| Environment variables, stores and optional features | [Configuration](configuration.md) |
| Search, sorting and concurrent writes by engine | [Databases](databases.md) |
| What listeners receive and when they run | [Events](events.md) |
| The Halogen equivalent of a Filament declaration | [Filament map](filament-map.md) |
| Route names and typed URLs | [Labels and URLs](../resources/labels-and-urls.md#routes) |

## Why checks run at different times

Consider a select that lists customers on an order. The compiler can check the type of :rust[the order's customer ID column]:go[the pointer to the order's customer ID]. Only at boot can Halogen check which resources the panel registered. Only on a request can it decide which customers the signed-in user may see.

## Diagnostics

Search for a few words from the message. Leave out names from your application.

- [Boot and compile errors](boot-errors.md) covers panel settings, integrations, actions and compiler messages.
- [Resource boot errors](boot-resources.md) covers models, relationships, policies and tenants.
- [Form and table boot errors](boot-forms.md) covers fields, columns, queries and sources.

If the panel starts but a field is missing for one user, check [authorization](../users-and-access/authorization.md) and [test the form](../test-and-deploy/test-resources.md) as that user.

## Package APIs

For an option's effect, open the component guide, such as [Text input](../forms/text-input.md). For its wire format, see the [schema](../shared/schema.md). Choose your installed version for signatures.

:::rust
| Crate | Contents |
|---|---|
| [halogen](https://docs.rs/halogen/latest/halogen/) | Panels, builders, integrations and tests |
| [halogen-macros](https://docs.rs/halogen-macros/latest/halogen_macros/) | Attributes and derives |
| [halogen-schema](https://docs.rs/halogen-schema/latest/halogen_schema/) | Wire types |
| [halogen-react](https://docs.rs/halogen-react/latest/halogen_react/) | Embedded renderer and generator stubs |
:::

:::go
For a local lookup, run `go doc halogenhq.dev/halogen/form.TextInput` in your module.

| Area | Packages |
|---|---|
| Panels and pages | [halogen](https://pkg.go.dev/halogenhq.dev/halogen), [navigation](https://pkg.go.dev/halogenhq.dev/halogen/navigation), [views](https://pkg.go.dev/halogenhq.dev/halogen/views), [react](https://pkg.go.dev/halogenhq.dev/halogen/react), [schema](https://pkg.go.dev/halogenhq.dev/halogen/schema) |
| Resources | [form](https://pkg.go.dev/halogenhq.dev/halogen/form), [table](https://pkg.go.dev/halogenhq.dev/halogen/table), [entries](https://pkg.go.dev/halogenhq.dev/halogen/entries), [action](https://pkg.go.dev/halogenhq.dev/halogen/action), [widgets](https://pkg.go.dev/halogenhq.dev/halogen/widgets), [richcontent](https://pkg.go.dev/halogenhq.dev/halogen/richcontent) |
| Access and language | [ability](https://pkg.go.dev/halogenhq.dev/halogen/ability), [accounts](https://pkg.go.dev/halogenhq.dev/halogen/accounts), [tenancy](https://pkg.go.dev/halogenhq.dev/halogen/tenancy), [i18n](https://pkg.go.dev/halogenhq.dev/halogen/i18n) |
| Stores | [activitylog](https://pkg.go.dev/halogenhq.dev/halogen/activitylog), [savedviews](https://pkg.go.dev/halogenhq.dev/halogen/savedviews), [databasenotifications](https://pkg.go.dev/halogenhq.dev/halogen/databasenotifications), [collaboration](https://pkg.go.dev/halogenhq.dev/halogen/collaboration), [discussions](https://pkg.go.dev/halogenhq.dev/halogen/discussions) |
| Transfers | [export](https://pkg.go.dev/halogenhq.dev/halogen/export), [export/xlsx](https://pkg.go.dev/halogenhq.dev/halogen/export/xlsx), [imports](https://pkg.go.dev/halogenhq.dev/halogen/imports), [imports/xlsx](https://pkg.go.dev/halogenhq.dev/halogen/imports/xlsx) |
| Integrations | [ai](https://pkg.go.dev/halogenhq.dev/halogen/ai), [api](https://pkg.go.dev/halogenhq.dev/halogen/api), [assistant](https://pkg.go.dev/halogenhq.dev/halogen/assistant), [mcp](https://pkg.go.dev/halogenhq.dev/halogen/mcp) |
| Tools | [console](https://pkg.go.dev/halogenhq.dev/halogen/console), [halogentest](https://pkg.go.dev/halogenhq.dev/halogen/halogentest), [halogentest/conformance](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance) |
:::
