---
title: "Release and support policy"
description: Which Halogen release lines receive fixes, which Laravel each runs on, how every package shares one version and what plugins and themes can rely on.
type: reference
related:
  - shared/changelog
  - upgrade
  - shared/schema
  - extending/themes
  - shared/security-policy
---

Halogen 0.5 runs on Laravel 0.4. Use the same Halogen version for your backend, renderer and frontend packages. The Go module starts at `v0.5.0`.

## Supported lines

Before 1.0, only the latest minor receives bug and security fixes. Read the upgrade guide before changing minors. A minor can change public APIs. Patches preserve compatibility within a line, subject to [one rule for Rust struct literals](#what-a-patch-release-may-add).

| Halogen | Laravel | First release | Fix coverage |
|---|---|---|---|
| 0.5 | 0.4 | 0.5.0 (2026-12-21, Rust and Go) | Bug and security fixes |
| 0.4 | 0.4 | 0.4.0 (2026-12-17) | Superseded by 0.5 |
| 0.3 | 0.3 | 0.3.0 (2026-12-15) | None, superseded by 0.4 |
| 0.2 | 0.3 | 0.2.0 (2026-12-10) | None, superseded by 0.3 |
| 0.1 | 0.2 | 0.1.0 (2026-12-08) | None, superseded by 0.2 |

The [changelog](changelog.md) lists releases. The [Rust](../rust/getting-started/compatibility.md) and [Go](../go/getting-started/compatibility.md) references list supported compilers, frameworks and databases. Each language, framework and database vendor sets its own support period. Halogen doesn't extend it.

## What a patch release may add

End Rust literals for public structs that implement `Default` with `..Default::default()`. A patch may add optional fields to these structs in any Halogen crate. For example, `halogen::schema` types can gain fields along with [the contract](schema.md).

A struct without `Default`, such as `Notification`, has a required value with no neutral default. Patches add no fields to those structs, so a complete literal stays complete. No other patch change may break compilation.

In Go, use keyed struct literals. Go gives an omitted field its zero value.

## Laravel versions [#laravel-versions]

Halogen numbers its releases independently. A Halogen minor targets one Laravel minor, the same in Rust and Go. Halogen 0.4 and 0.5 both use Laravel 0.4. Halogen 0.6.0 takes Laravel 0.5.

- **Rust** uses the caret requirement `laravel-rust = "0.4.0"` for Halogen 0.5. A range spanning two minors could resolve two copies with incompatible types in Halogen's public API.
- **Go** requires `go.laravel.com v0.4.0` for Halogen 0.5. Check the version your application selects. Go can select a higher minor if another requirement asks for it.

Moving to another Laravel minor takes a Halogen minor and both upgrade guides. A Laravel patch needs no Halogen release. CI checks the minimum on pull requests, the latest compatible patch in the full matrix and Laravel's `0.x` branches weekly. The weekly run detects changes ahead of a framework release.

## One version for every package

| Registry | Packages |
|---|---|
| crates.io | `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react` |
| npm | `@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance` |
| Go module proxy | `halogenhq.dev/halogen`, with its renderer package `halogenhq.dev/halogen/react` |

Halogen's crates and npm packages require their Halogen dependencies at matching exact versions. Build extensions and run conformance checks with the packages for the renderer you serve. Each release has one changelog section and each language's upgrade instructions.

The module lives in `go/`, so the release workflow tags it as `go/vX.Y.Z` on the same commit as `vX.Y.Z`. Use `v0.5.0` in `go.mod` for `go/v0.5.0`. Earlier Go builds have only commit pseudo-versions and carry no API guarantee. From major version 2, include the major in the module path, as in `halogenhq.dev/halogen/v2`.

Between releases, the crates and npm packages on `main` carry a development version such as `0.5.0-dev.0`. Registries don't publish it. A plugin targeting that build requires its development version and [pins the crates to a Git commit](../extending/publish-a-plugin.md#build-on-halogen-between-two-releases).

## Feature and fix policy

Development happens on `main`. Compatible features can ship in the next patch of the latest line. Before 1.0, breaking changes wait for a Halogen minor, even if the Laravel requirement stays the same.

| Coverage | Before 1.0 | From 1.0 |
|---|---|---|
| Features | The latest minor | The latest major |
| Bug fixes | The latest minor | The latest major, and its predecessor until the following major ships |
| Security fixes | The latest minor | The latest major, and its predecessor for one year after its successor's release |

Use [private reporting](security-policy.md) for security problems. Keep them out of public issues.

## Tags and publication

Maintainers run the release workflow twice from the same base, either `main` or a release line. For 0.5.0 the base is `release/0.5`.

1. **Prepare** checks the version's `CHANGELOG.md` section and the committed copies. It writes crate and npm versions and pushes `release/X.Y.Z`. CI runs the full matrix, checks the copies, packs npm packages and verifies the Go module.
2. **Publish** requires passing checks and a maintainer's approval in the `release` environment. Trusted publishing sends the crates and npm packages to their registries. The workflow tags `vX.Y.Z`, creates the GitHub release `X.Y.Z` with the changelog notes and tags `go/vX.Y.Z`. It merges back into the base, which takes the next patch's development version, such as `0.5.1-dev.0`.

Tags stay fixed. Correct mistakes in a later release and retract a broken Go version in that release's `go.mod`. A prerelease identifier such as `1.0.0-rc.1` marks the GitHub release as a prerelease.

## Schema compatibility

Resources and schema pages carry `v: 1` through Halogen 0.5. The integer tracks the wire format independently of the product version.

Before 1.0, patches can add optional properties. A minor can rename or remove properties within schema version 1. Its guide documents the changes, as in [0.3's flag renames](../rust/upgrade/0-3.md#schema-flags).

At 1.0, the version 1 corpus freezes. Optional properties and additional built-ins can still use that version. Removing or renaming a property, requiring it, narrowing its type or changing its meaning takes another schema version. That version ships with a product major in its own directory, such as `contract/v2/`.

Renderers read their own schema version and its predecessor and test against the preceding frozen corpus. Plugins read only their declared version. At boot the panel rejects any renderer, plugin or asset module whose declared version differs from the backend's. See [schema versioning](schema.md#versioning).

## What plugins and themes rely on

The following interfaces form the compatibility guarantee for plugins, themes and icon sets.

| Surface | What it holds |
|---|---|
| The backend's plugin API | The plugin's identity, schema version and configuration, what it installs in the application, its registration and boot lifecycle, the panel builders that it calls during registration, and asset modules with their manifests. The [plugin reference](../extending/build-a-plugin.md#registration) lists the API items. |
| The registry | `@halogenhq/core/registry`: `registerHalogenComponent`, `registerHalogenPage`, `registerHalogenElement`, `registerHalogenIcon` and `registerHalogenEditorExtensions` |
| The element contract | [What a custom element receives and sends](element-contract.md): props as properties, `controlId`, `pageTitle` and `describedBy`, the `halogen-change` and `halogen-layout` events, `focusout`, and the light DOM |
| The import map's specifiers | Halogen's `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core`, and the React renderer's `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react` |
| `@halogenhq/react`'s exports | [Its entry](javascript-react.md) for components that render inside the panel, and `@halogenhq/react/app.css` |
| Render hook names | [The places](../extending/render-hooks.md#places) that a render hook names, such as `headEnd` and `loginFormBefore` |
| Write events | [Record creation, update and deletion, and record and bulk action events](../rust/concepts/writes.md#hooks-and-write-events), with their actor, origin, resource, key and changed fields |
| The theme contract | [Its version](#the-theme-contracts-version), with the design tokens and the CSS hooks that the version freezes |
| The tokens | [Design tokens](design-tokens.md): the CSS custom properties that a theme sets, with the sidebar's and the content's widths, the corner radius and the density among them |
| The CSS hooks | [The `data-halogen-*` attributes](css-hooks.md) that name the panel's parts and their states |
| Icon aliases and drawings | [The places](icons.md#panel-aliases) where a panel shows an icon of its own, which an icon set gives icons, and [what a drawing holds](icons.md#what-a-drawing-holds): SVG's basic shapes and their geometry and paint attributes |

Before 1.0, a minor can rename or remove an interface without an alias or deprecation period. For example, 0.3 named setters after their arguments. The [upgrade guides](../rust/upgrade/index.md) map each change to its replacement.

From 1.0, these rules apply to every interface in the table.

- **Additions arrive in minor releases.** Adding a method, export, specifier, event, token, hook, value or state leaves existing behavior intact.
- **Renames wait for a major release, with one minor of overlap.** The minor before it carries both names and deprecates the old one where the language supports it, so a plugin or theme can adopt the replacement before the old name goes.
- **Removals wait for a major release.** The minor before it names the replacement.

Other details can change without notice. That includes the renderer's markup, classes, `data-slot` values, internal modules and bundle files.

### Why a plugin's schema version must equal Halogen's

A renderer for version N can consume a backend's N-1 output. The [frontend conformance suite](frontend-conformance.md) checks this with each supported version's frozen corpus.

A plugin calls the backend's builders, so it receives the version the backend writes. Its prebuilt bundle uses its own release of `@halogenhq/core`. Your application can't rebuild that bundle. A plugin for N-1 would have to interpret untested version N props and components. Boot rejects that mismatch for the plugin and each asset module and names the package to upgrade.

### The theme contract's version

A packaged theme declares its [theme contract](../extending/themes.md#the-theme-contract) version independently of the product and schema. Halogen supports version 2. A panel rejects other versions at startup and identifies the package to upgrade.

- **A version grows.** A minor release can add tokens, hooks, values and states to it. A theme written before the addition keeps working.
- **A break starts the next version.** Renaming or removing a token or a hook, or changing what one means, gives the contract its next number. Before 1.0 a minor release can do that, and its upgrade guide maps each old name to its replacement. From 1.0 it waits for a major release.
- **A panel draws one version.** A stylesheet for another version would set tokens that nothing reads, so the theme needs a release for the version that Halogen draws.

Colors, shadows and spacing can change within a version while default tokens maintain the contrast rules. Set any token whose exact value your theme depends on.

Your application's own stylesheet declares no version. The same compatibility rules apply to the tokens and hooks it uses.

## Documentation lines

Read `0.x` for the latest released crates, Go module and npm packages. Read `main` for development builds from that branch. The language switch keeps the documentation line, page and anchor where the other language has them. Shared pages cover the wire, browser behavior and project policies.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Schema versioning](schema.md#versioning)
- How-to: [Build and style a theme](../extending/themes.md#style)
- Reference: [Release history](changelog.md)
- Reference: [Report a vulnerability](security-policy.md)
