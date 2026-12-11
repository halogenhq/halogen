---
title: "Release and support policy"
description: Release lines, fix coverage, synchronized packages, stable plugin and theme surfaces, schema compatibility and immutable tags.
type: reference
related:
  - shared/changelog
  - shared/schema
  - shared/security-policy
  - upgrade
---

Halogen releases its backend and frontend packages as one product. This policy defines which releases receive fixes and what extensions can rely on when an application upgrades.

## Supported lines

Before 1.0, only the latest minor receives bug and security fixes. A minor release may change public APIs; its upgrade guide describes the required application edits. A patch release preserves compatibility within its line.

| Line | Fix coverage |
|---|---|
| 0.2 | Supported until the next minor release |
| 0.1 | Superseded by 0.2 |

The [changelog](changelog.md) records published releases. Each edition's [requirements reference](../rust/getting-started/compatibility.md) lists compiler, framework and database compatibility. Vendors set their own support periods, separate from Halogen's coverage.

## One version for every package

| Distribution | Packages |
|---|---|
| Backend packages | `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react` and the Go module `halogenhq.dev/halogen` |
| npm | `@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance` |

Use the backend and renderer from the same Halogen release. Build extensions and run conformance suites with that release's npm packages. One changelog and each edition's upgrade guides describe the product release.

The Go module joins tagged product releases at parity. Until then, it resolves by a commit's pseudo-version and carries no tagged API promise. After parity, `go/vX.Y.Z` and `vX.Y.Z` name the same commit. Module majors from 2 onward add `/v2`, or the corresponding later suffix, to the module path.

## Feature and fix policy

Features target the development branch and ship in the latest release line. Before 1.0, that line is the latest minor. From 1.0, features target the latest major. Bug fixes cover that major and its predecessor until the following major ships.

Before 1.0, security fixes cover only the latest minor. From 1.0, they cover the latest major and its predecessor. The predecessor receives them for one year after its successor's release. Report security problems through [private vulnerability reporting](security-policy.md).

## Tags and publication

The release workflow prepares a branch from the handwritten changelog section, writes package versions and runs CI. Publication waits for the release commit's checks. It then publishes packages, creates tags and the GitHub release, and merges the release branch.

Tags never move. Another release corrects a bad release; a later module release retracts a broken Go module version. A prerelease identifier marks both the preview tag and its GitHub release as a prerelease.

## Schema compatibility

The wire carries a separate integer, `v: 1`. Product version 0.2 doesn't mean schema version 2. Optional additions extend a schema major. Removing or renaming a property, making it required, narrowing its type or changing its meaning requires another schema major.

A breaking wire change belongs to a product major and a separate contract directory. Renderers also read the schema major before their own, and its frozen corpus remains part of conformance. Plugins read only their declared schema version. Boot compares the renderer's, each plugin's and each asset module's declared version with the backend's and refuses mismatches. The [schema reference](schema.md#versioning) defines the wire rules.

## What plugins and themes rely on

Plugins and themes can rely on these surfaces across releases:

| Surface | What it holds |
|---|---|
| The backend's plugin API | The plugin's identity, schema version, configuration, registration and boot lifecycle; the panel builders used during registration; and asset modules with their manifests. The [plugin reference](../rust/plugins/reference.md) lists the API items. |
| The registry | `@halogenhq/core/registry`: `registerHalogenComponent`, `registerHalogenPage`, `registerHalogenElement`, `registerHalogenIcon` and `registerHalogenEditorExtensions` |
| The element contract | [What a custom element receives and sends](element-contract.md): props as properties, `controlId`, `pageTitle` and `describedBy`, the `halogen-change` and `halogen-layout` events, `focusout`, and the light DOM |
| The import map's specifiers | Halogen's `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, and the React renderer's `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@tiptap/core` |
| `@halogenhq/react`'s exports | [Its entry](javascript-react.md) for components that render inside the panel, and `@halogenhq/react/app.css` |
| Render hook names | [The places](render-hook-places.md) a render hook names, such as `headEnd` and `loginFormBefore` |
| Write events | [Record creation, update and deletion, and record and bulk action events](../rust/concepts/writes.md#hooks-and-write-events), with their actor, resource, key and changed fields |
| The tokens | [Design tokens](design-tokens.md): the CSS custom properties a theme sets |
| The CSS hooks | [The `data-halogen-*` attributes](css-hooks.md) that name the panel's parts and their states |

Each surface follows the same release rules:

- **Additions arrive in minor releases.** Adding a method, export, specifier, event, token, hook, value or state leaves existing behavior intact.
- **Renames wait for a major release, with one minor of overlap.** The preceding minor carries both names and deprecates the old one where the language supports it. Plugins and themes can adopt the replacement before the old name is removed.
- **Removals wait for a major release.** The preceding minor identifies the replacement.

Before 1.0, every minor may break compatibility. A rename offers both names in one minor and removes the old name in the next. Each release's [upgrade guide](../rust/upgrade/index.md) lists its renames.

A plugin or theme relies on everything outside these surfaces at its own risk:

- The renderer's markup.
- Its classes and `data-slot` values.
- Its internal modules.
- The files inside its bundle.

### Why a plugin's schema version must equal Halogen's

A plugin and each of its asset modules must declare Halogen's schema version. Boot refuses a mismatch. A renderer also reads the version before its own, but that guarantee covers a different direction of compatibility.

The backend writes its own schema version through the same builders the plugin's backend code calls. A renderer of version N can read a backend that writes N-1: a later reader consumes an earlier writer's output. The [frontend conformance suite](frontend-conformance.md) proves that support against the frozen corpus of every version the renderer reads.

A plugin's bundle is prebuilt against its release of `@halogenhq/core`; the application can't rebuild it. A bundle built for N-1 would instead read version N output, including props and components it hasn't been tested against. Refusing it at boot identifies the plugin to update before it draws an incorrect page.

## Documentation lines

`0.x` serves release documentation and `main` serves development documentation. Read the line that matches your resolved packages. Switching editions keeps the version, page and anchor where the other edition has them. Shared pages describe the common wire, browser behavior and project policies.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Schema versioning](schema.md#versioning)
- Reference: [Release history](changelog.md)
- Reference: [Report a vulnerability](security-policy.md)
