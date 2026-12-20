---
title: "Release and support policy"
description: Which Halogen release lines receive fixes, which Laravel each runs on, how every package shares one version and what plugins and themes can rely on.
type: reference
related:
  - shared/changelog
  - upgrade
  - shared/schema
  - shared/themes
  - shared/security-policy
---

Halogen releases its backend and frontend packages as one product, at one version. This policy says which releases receive fixes, which Laravel each one runs on, how a release is published and what an extension can rely on across an upgrade.

## Supported lines

Before 1.0, only the latest minor line receives bug and security fixes. A minor release may change public APIs, and its upgrade guide lists the edits that an application makes. A patch release keeps compatibility within its line, with [one kind of addition](#what-a-patch-release-may-add) to allow for in Rust.

| Line | Laravel | First release | Fix coverage |
|---|---|---|---|
| 0.4 | 0.4 | 2026-12-17 | Fixes ship in 0.5.0. An urgent fix ships as a 0.4 patch, cut from `v0.4.1` |
| 0.3 | 0.3 | 2026-12-15 | None, superseded by 0.4 |
| 0.2 | 0.3 | 2026-12-10 | None, superseded by 0.3 |
| 0.1 | 0.2 | 2026-12-08 | None, superseded by 0.2 |

0.5.0 runs on Laravel 0.4 in Rust and Go, is cut from `release/0.5` and is the Go module's first release. Until then, the Go module has no release, and a Go application follows `main` by a commit's pseudo-version.

The [changelog](changelog.md) records each release. Each language's [compatibility reference](../rust/getting-started/compatibility.md) lists the compiler, framework and database versions that it supports. The languages, Laravel and the database vendors set their own support periods, and Halogen's coverage doesn't extend them.

## What a patch release may add

A patch may add an optional field to a public struct that has `Default`, so end a literal of one with `..Default::default()`. It adds no field to a struct without `Default`.

The rule covers every struct of Halogen's crates, such as those of `halogen::schema`, which gain a field as [the contract](schema.md) does. A struct without `Default`, such as `Notification`, holds a required value that has no neutral choice, and a literal that names its every field stays complete within its line. Nothing else in a patch may stop an application's code from compiling.

Go needs no such ending: a literal that names its fields leaves an added field at its zero value.

## Laravel versions [#laravel-versions]

Each Halogen minor names the Laravel minor that it runs on, the same in Rust and Go: Halogen 0.4 and 0.5 run on Laravel 0.4, and Halogen 0.6 on Laravel 0.5. Halogen's number doesn't follow Laravel's.

- **One Laravel minor per Halogen minor.** Halogen 0.5 requires `laravel-rust` 0.4 and `go.laravel.com` v0.4.0. A range over two minors could resolve two copies of Laravel whose types don't match, and Laravel's types are part of Halogen's public API.
- **Each Laravel minor brings a Halogen minor,** never a patch. Your application takes Laravel's changes and Halogen's in the same step, with both upgrade guides.
- **A Laravel patch release needs no Halogen release.** The repository tests each language at its minimum, at the framework's latest patch release and, each week, on its `0.x` branch, which shows the next minor's changes before Laravel tags it.
- **Between two Laravel minors, Halogen ships patch releases.** A change that would break an application waits for the next minor.

## One version for every package

| Registry | Packages |
|---|---|
| crates.io | `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react` |
| npm | `@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance` |
| Go module proxy | `halogenhq.dev/halogen`, with its renderer package `halogenhq.dev/halogen/react` |

Take the backend and the renderer from the same release. Halogen's crates require each other at their exact version, and so do its npm packages, so a package manager refuses a mix of releases. Build extensions and run the conformance suites with that release's npm packages. One changelog section describes each release, and each language's upgrade guides give its steps.

Between two releases, `main` carries the next release's development version, such as `0.5.0-dev.0`, which no registry has. A plugin that builds on `main` requires that version and [takes Halogen's crates from git](../rust/plugins/publish.md#build-on-halogen-between-two-releases), pinned to a commit.

The Go module joins the tagged releases at 0.5.0. From that release on, `go/vX.Y.Z` and `vX.Y.Z` name the same commit, since Go prefixes the tags of a module in a subdirectory with its directory. Before it, the module resolves by a commit's pseudo-version and promises no API. From major version 2, the module path carries the major suffix that Go requires, such as `halogenhq.dev/halogen/v2`.

## Feature and fix policy

Features land on `main`, the development branch. They ship in the next patch release of the latest line when they break nothing, and in the next minor release when they do. While `main` leads to 0.5.0, everything that lands on it ships in 0.5.0.

| Coverage | Before 1.0 | From 1.0 |
|---|---|---|
| Features | The latest minor | The latest major |
| Bug fixes | The latest minor | The latest major, and its predecessor until the following major ships |
| Security fixes | The latest minor | The latest major, and its predecessor for one year after its successor's release |

Report a security problem through [private vulnerability reporting](security-policy.md), never in a public issue.

## Tags and publication

The maintainer dispatches the release workflow from `main` twice:

1. **Prepare.** It checks that `CHANGELOG.md` has the version's section, writes the version into every crate and npm package, and pushes the commit to `release/X.Y.Z`. That branch's CI runs the full matrix and packs the npm packages and the Go module.
2. **Publish.** Once that CI passes and a maintainer approves the `release` environment, it publishes the crates and the npm packages through trusted publishing. It tags the commit `vX.Y.Z`, and `go/vX.Y.Z` for the Go module, and creates a GitHub release titled `X.Y.Z` with the changelog section as its notes. It then merges the release branch into `main`, which takes the next patch's development version, such as `0.5.1-dev.0`.

Tags never move. A later release corrects a bad one, and a later release's `go.mod` retracts a broken Go module version. A version with a prerelease identifier, such as `1.0.0-rc.1`, makes its GitHub release a prerelease.

## Schema compatibility

Every resource and schema page carries the schema version as `v: 1`. It's an integer of its own, apart from the product version: every release up to 0.4 writes schema version 1.

Before 1.0, schema version 1 stays open. A patch release adds optional properties at most. A minor release may rename or remove a property within it, as 0.3 [renamed several flags](../rust/upgrade/0-3.md#schema-flags), and its upgrade guide lists each change.

At 1.0, the version 1 corpus freezes. From then on, optional properties and additional built-ins stay within a schema version. Removing or renaming a property, making it required, narrowing its type or changing its meaning needs the next schema version. That version belongs to a product major and starts a contract directory of its own, such as `contract/v2/`.

A renderer reads its own schema version and the one before it, whose frozen corpus stays in its conformance suite. A plugin reads only the version that it declares. At boot, the panel compares the renderer's, each plugin's and each asset module's declared version with the backend's and refuses a mismatch. The [schema reference](schema.md#versioning) gives the wire rules.

## What plugins and themes rely on

Plugins, themes and icon sets can rely on these surfaces across releases:

| Surface | What it holds |
|---|---|
| The backend's plugin API | The plugin's identity, schema version and configuration, what it installs in the application, its registration and boot lifecycle, the panel builders that it calls during registration, and asset modules with their manifests. The [plugin reference](../rust/plugins/reference.md) lists the API items. |
| The registry | `@halogenhq/core/registry`: `registerHalogenComponent`, `registerHalogenPage`, `registerHalogenElement`, `registerHalogenIcon` and `registerHalogenEditorExtensions` |
| The element contract | [What a custom element receives and sends](element-contract.md): props as properties, `controlId`, `pageTitle` and `describedBy`, the `halogen-change` and `halogen-layout` events, `focusout`, and the light DOM |
| The import map's specifiers | Halogen's `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core`, and the React renderer's `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react` |
| `@halogenhq/react`'s exports | [Its entry](javascript-react.md) for components that render inside the panel, and `@halogenhq/react/app.css` |
| Render hook names | [The places](render-hook-places.md) that a render hook names, such as `headEnd` and `loginFormBefore` |
| Write events | [Record creation, update and deletion, and record and bulk action events](../rust/concepts/writes.md#hooks-and-write-events), with their actor, origin, resource, key and changed fields |
| The theme contract | [Its version](#the-theme-contracts-version), with the design tokens and the CSS hooks that the version freezes |
| The tokens | [Design tokens](design-tokens.md): the CSS custom properties that a theme sets, with the sidebar's and the content's widths, the corner radius and the density among them |
| The CSS hooks | [The `data-halogen-*` attributes](css-hooks.md) that name the panel's parts and their states |
| Icon aliases and drawings | [The places](icons.md#panel-aliases) where a panel shows an icon of its own, which an icon set gives icons, and [what a drawing holds](icons.md#what-a-drawing-holds): SVG's basic shapes and their geometry and paint attributes |

From 1.0, each surface follows the same rules:

- **Additions arrive in minor releases.** Adding a method, export, specifier, event, token, hook, value or state leaves existing behavior intact.
- **Renames wait for a major release, with one minor of overlap.** The minor before it carries both names and deprecates the old one where the language supports it, so a plugin or theme can adopt the replacement before the old name goes.
- **Removals wait for a major release.** The minor before it names the replacement.

Before 1.0, a minor release may rename or remove any of these surfaces with no overlap, as 0.3 renamed the builders' setters by the arguments they take. Halogen keeps no alias or deprecated path between minors. Each release's [upgrade guide](../rust/upgrade/index.md) lists its renames and removals with their replacements.

A plugin or theme relies on everything outside these surfaces at its own risk:

- The renderer's markup.
- Its classes and `data-slot` values.
- Its internal modules.
- The files inside its bundle.

### Why a plugin's schema version must equal Halogen's

A plugin and each of its asset modules must declare Halogen's schema version, and boot refuses a mismatch. A renderer reads the version before its own as well, but that guarantee runs in the other direction.

The backend writes its own schema version through the same builders that the plugin's backend code calls. A renderer of version N can read a backend that writes N-1, since a later reader consumes an earlier writer's output. The [frontend conformance suite](frontend-conformance.md) proves that support against the frozen corpus of every version that the renderer reads.

A plugin's bundle is prebuilt against its release of `@halogenhq/core`, and the application can't rebuild it. A bundle built for N-1 would read version N output, with props and components that it was never tested against. Refusing it at boot names the plugin to update before it draws a wrong page.

### The theme contract's version

A theme that a package ships declares the version of the [theme contract](themes.md#the-theme-contract) that it targets, an integer apart from the product's version and the schema's. Halogen draws version 2. A panel refuses to start with a theme for any other version, and the message says which package to update.

- **A version grows.** A minor release can add tokens, hooks, values and states to it. A theme written before the addition keeps working.
- **A break starts the next version.** Renaming or removing a token or a hook, or changing what one means, gives the contract its next number. Before 1.0 a minor release can do that, and its upgrade guide maps each old name to its replacement. From 1.0 it waits for a major release.
- **A panel draws one version.** A stylesheet for another version would set tokens that nothing reads, so the theme needs a release for the version that Halogen draws.

Values aren't frozen. A release can adjust a color, a shadow or a spacing within a version, as long as the default tokens keep the contrast rules. A theme that depends on a value sets the token itself.

The contract covers what a theme may rely on, not what your application's own stylesheet may do. An application theme has no version to declare, and the tokens and hooks that it uses follow the same rules.

## Documentation lines

`0.x` serves the documentation of the latest release, and `main` serves the development branch. Read the line that matches your resolved packages: `0.x` for an application on the latest release's crates and npm packages, and `main` for a Go application, whose module resolves by pseudo-version until 0.5.0. The language switch keeps the version, page and anchor where the other language has them. Shared pages describe the common wire, browser behavior and project policies.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Schema versioning](schema.md#versioning)
- How-to: [Build and style a theme](themes.md)
- Reference: [Release history](changelog.md)
- Reference: [Report a vulnerability](security-policy.md)
