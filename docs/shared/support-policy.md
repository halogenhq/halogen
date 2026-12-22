---
title: Support policy
description: Check release coverage, framework requirements and compatibility for renderers, plugins and themes.
type: reference
related:
  - shared/schema
  - shared/contributing
  - shared/design-tokens
---

Use the same Halogen release for the backend, renderer and frontend packages. Before 1.0 only the latest minor receives features, bug fixes and security fixes.

## Laravel versions [#laravel-versions]

| Halogen | Laravel | Coverage |
|---|---|---|
| 0.5 | 0.4 | Supported |
| 0.4 | 0.4 | Ended |
| 0.3 and 0.2 | 0.3 | Ended |
| 0.1 | 0.2 | Ended |

Each Halogen minor targets one Laravel minor. Check the version your application resolves. Moving to Laravel 0.5 requires Halogen 0.6. A compatible Laravel patch needs no Halogen release.

A Halogen patch can add compatible features and optional fields to types that supply defaults. Use named fields and defaults when constructing them. A pre-1.0 minor can change public APIs without aliases. Read the upgrade guide before switching lines.

From 1.0, features target the latest major. Its predecessor receives bug fixes until the next major ships and security fixes for one year after its successor ships.

## What plugins and themes rely on

Compatibility covers plugin registration and boot, configuration, builders, write events, asset declarations, [registry and package exports](javascript-core.md), [element properties and events](element-contract.md), [shared imports](renderer-contract.md#the-import-map), render hook places, icon aliases and drawings, tokens and CSS hooks. Internal markup and default colors can change.

From 1.0, minor releases can extend these interfaces. Renames and removals wait for a major. The preceding minor names replacements and carries both names for a rename.

Match the panel's [schema version](schema.md#versioning) at boot. Renderers test the current and preceding frozen formats. A plugin's prebuilt module targets only its declared version.

### The theme contract's version [#the-theme-contracts-version]

Packaged themes target version 2 independently of the schema. A different version fails boot. Adding tokens, hooks, values or states preserves the contract. Removing, renaming or changing their meaning increments its version. Application stylesheets declare no version.

## Changelog [#changelog]

Read `0.x` for releases and `main` for development. The [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) supplies the [release notes](https://github.com/halogenhq/halogen/releases).

| Line | Changes |
|---|---|
| 0.5 | [0.5.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#050---2026-12-21) |
| 0.4 | [0.4.1](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#041---2026-12-17), [0.4.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#040---2026-12-17) |
| Earlier previews | [0.3.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#030---2026-12-15), [0.2.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#020---2026-12-10), [0.1.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#010---2026-12-08) |

From 0.5.0 the module tag `go/vX.Y.Z` shares the commit of `vX.Y.Z`. Request `vX.Y.Z` in the module file. Tags stay fixed. Correct a broken release in a later version and retract the affected module version there. Development versions on `main` need a matching source checkout.

Coordinate `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react`, `@halogenhq/core`, `@halogenhq/react`, `@halogenhq/conformance` and `halogenhq.dev/halogen`. The module includes `halogenhq.dev/halogen/react`.

## Report a vulnerability [#security-policy]

[Report privately on GitHub](https://github.com/halogenhq/halogen/security/advisories/new). Include the package, version or commit, reproduction steps, required access and impact. Keep details out of public discussions. Report dependency defects upstream. If ownership is unclear, Halogen maintainers can forward the report.

Maintainers confirm the report and publish an advisory with the fix. They credit reporters unless they decline. Read the [security policy](https://github.com/halogenhq/halogen/blob/main/.github/SECURITY.md) for coverage.
