---
title: Reference
description: Lookup pages for commands, configuration, errors, events, routes, schema types and Filament equivalents.
type: explanation
related:
  - reference/server-api
  - reference/boot-errors
  - reference/filament-map
  - reference/commands
---

Reference collects the names, messages and wire formats used across a panel. Start here to identify a command, diagnose a failed boot or inspect a route. For a field's options or a task involving one feature, use the reference pages beside that feature's guides.

```mermaid
flowchart LR
    Lookup[Reference lookup] --> Guide[Guide in the feature area]
    Lookup --> API[Rust signatures on docs.rs]
    Guide --> Component[Component reference in the same area]
```

A lookup identifies the relevant API and links to its guide. Component references explain individual options; docs.rs supplies their signatures and trait bounds. Read the documentation for the release in your `Cargo.lock`.

For example, the release check for Shop is:

```shell
laravel halogen:doctor --strict
```

[Console commands](commands.md#halogendoctor) describes its flags and exit codes. [Check a release with `halogen:doctor`](../deployment/doctor.md) explains each finding.

## Guides

- [Forms](../forms/index.md), [Tables](../tables/index.md) and [Infolists](../infolists/index.md) pair component references with guides for their use.
- [Dashboards and widgets](../widgets/index.md) covers the pages that summarize records.
- [Actions](../actions/reference.md), [`#[halogen::resource]`](../resources/definition.md), [`Plugin`](../plugins/reference.md) and [`halogen::testing`](../testing/reference.md) list the methods of their traits and builders.
- [HTTP API reference](../../shared/http-api.md) describes requests from scripts and API clients.
- [What the compiler and the boot check catch](../concepts/type-safety.md) explains where configuration is checked. [The schema](../concepts/schema-and-renderers.md) explains what the server sends a renderer.
- [Halogen for Filament developers](../getting-started/coming-from-filament.md) introduces the design differences behind the name map.

## Reference

| Page | Look here for |
|---|---|
| [Rust API (docs.rs)](server-api.md) | The four crates, their modules, and how to read them on docs.rs |
| [Console commands](commands.md) | Every `halogen:*` and `make:halogen-*` command with its flags |
| [Configuration and environment](configuration.md) | The environment variables and config sections a panel reads |
| [Cargo features](optional-features.md) | The features of each crate, and which are on by default |
| [Boot checks and errors](boot-errors.md) | Every message that stops a panel from booting, with its fix, and the common compile errors |
| [Events](events.md) | The write, security, account, realtime and AI events, with their fields |
| [Routes and query strings](routes.md) | Every route a panel registers, and the query string of a list |
| [Schema](../../shared/schema.md) | The schema's version, its page components and its generated TypeScript types |
| [`@halogenhq/core` and `@halogenhq/react`](../../shared/javascript-core.md) | What your frontend code imports, as type tables |
| [Translation keys](../panels/languages.md) | The groups of Halogen's catalog and how to reword or translate them |
| [Keyboard shortcuts](../../shared/keyboard-shortcuts.md) | Every key the panel answers, and the rules for your own bindings |
| [Glossary](../../shared/glossary.md) | Every Halogen term in one line, with its Filament name |
| [Filament to Halogen](filament-map.md) | The full name map, for porting a Filament panel |
