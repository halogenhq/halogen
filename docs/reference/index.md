---
title: Reference
description: Lookup pages that cut across Halogen's areas, such as commands, Cargo features, boot errors, routes, events and the Filament name map.
type: concept
related:
  - reference/rust-api
  - reference/boot-errors
  - reference/filament-map
  - reference/commands
---

This section lists command flags, boot errors, routes and event payloads. Use it when you know what you need to look up. Each page groups related entries into tables or short sections.

Component references live with their guides. `TextInput` is in Forms, `SelectFilter` in Tables, and the `Action` trait that Shop's `MarkAsShipped` implements is in Actions.

```mermaid
flowchart LR
    Lookup[Reference lookup] --> Guide[Guide in the feature area]
    Lookup --> API[Rust signatures on docs.rs]
    Guide --> Component[Component reference in the same area]
```

A lookup links to its feature guide and Rust signatures. Each feature area holds its component references.

## Reference

| Page | Look here for |
|---|---|
| [Rust API (docs.rs)](rust-api.md) | The four crates, their modules, and how to read them on docs.rs |
| [Console commands](commands.md) | Every `halogen:*` and `make:halogen-*` command with its flags |
| [Configuration and environment](configuration.md) | The environment variables and config sections a panel reads |
| [Cargo features](cargo-features.md) | The features of each crate, and which are on by default |
| [Boot checks and errors](boot-errors.md) | Every message that stops a panel from booting, with its fix, and the common compile errors |
| [Events](events.md) | The write, security, account, realtime and AI events, with their fields |
| [Routes and query strings](routes.md) | Every route a panel registers, and the query string of a list |
| [Schema](schema.md) | The schema's version, its page components and its generated TypeScript types |
| [`@halogenhq/core` and `@halogenhq/react`](javascript.md) | What your frontend code imports, as type tables |
| [Translation keys](translation-keys.md) | The groups of Halogen's catalog and how to reword or translate them |
| [Keyboard shortcuts](keyboard-shortcuts.md) | Every key the panel answers, and the rules for your own bindings |
| [Glossary](glossary.md) | Every Halogen term in one line, with its Filament name |
| [Filament to Halogen](filament-map.md) | The full name map, for porting a Filament panel |

## Where the rest of the reference lives

- **Components.** Each field, column, filter, entry, layout component and widget kind has a reference page in its area, with every option in a table and a section per method: [Forms](../forms/index.md), [Tables](../tables/index.md), [Infolists](../infolists/index.md) and [Dashboards and widgets](../dashboards-and-widgets/index.md).
- **Traits with many methods.** [`Action` and `ActionDefinition`](../actions/reference.md), [`#[halogen::resource]`](../resources/resource-attribute.md), [`Plugin`](../extending/plugin-reference.md), [`halogen::testing`](../testing/reference.md) and the [HTTP API reference](../ai-and-apis/http-api-reference.md).
- **Signatures.** docs.rs holds every public item of the crates, generated from the code, so it never goes stale on a signature or a trait bound. Each option section in these docs ends with a link to its item there. [Rust API (docs.rs)](rust-api.md) maps the crates' modules.

## A command lookup

To check Shop before a deployment, run:

```shell
laravel halogen:doctor --strict
```

[Console commands](commands.md#halogendoctor) lists the flags and exit codes. [Check a release with `halogen:doctor`](../production/doctor.md) explains how to address its findings.

## How the pages relate

A typical lookup starts with an error and ends at a guide. [Boot checks and errors](boot-errors.md) quotes each message, gives its cause and its fix, and links to the guide behind it. A port from Filament starts at [Filament to Halogen](filament-map.md), whose sections link to each area's pages.

The pages describe the Halogen release the docs are versioned with: read the ones of the version in your `Cargo.lock`.

## See also

- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)
- Concept: [The schema](../core-concepts/schema.md)
- How-to: [Check a release with `halogen:doctor`](../production/doctor.md)
- Getting started: [Halogen for Filament developers](../getting-started/coming-from-filament.md)
