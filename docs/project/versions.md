---
title: Version support
description: Release compatibility, support windows, package versions, and the schema contract.
type: reference
related:
  - project/upgrade
  - project/changelog
  - production/databases
  - reference/schema
  - project/security-policy
---

Halogen follows [Semantic Versioning](https://semver.org): before 1.0, a minor release may break your code, and a patch release never does.

## Supported versions

These compatibility lines describe the requirements used by the upgrade guides. Support windows apply to published releases.

| Version | Rust | Laravel for Rust | Bug fixes until | Security fixes until |
|---|---|---|---|---|
| 0.2 | 1.99 or later | 0.3.0 or later, below 0.4 | The release of 0.3 | The release of 0.3 |
| 0.1 | 1.99 or later | 0.2.0 or later, below 0.3 | The release of 0.2 | The release of 0.2 |

The local `v0.1.0` tag identifies milestone M1. A local tag does not establish a published release or start a support window. Check the [release history](changelog.md) before selecting a release.

Before 1.0, only the latest published minor release gets fixes, so upgrade to it to get them. The [upgrade guide](upgrade/index.md) lists what each minor release asks of your code.

## One version for every piece

Everything Halogen releases carries the same version, so its pieces always match:

| Piece | What it is |
|---|---|
| `halogen` | The crate that describes the panel and serves it |
| `halogen-macros` | The macros, such as `#[halogen::resource]`, which `halogen` re-exports |
| `halogen-schema` | The versioned types of the schema and of every page's props, which `halogen` re-exports as `halogen::schema` |
| `halogen-react` | The crate of the [renderer](../extending/renderers.md) that draws the panel with React, with its bundle embedded |
| `@halogenhq/core` | The npm package of the frontend's framework-free half, which every renderer and your own frontend code build on |
| `@halogenhq/react` | The npm package of the React renderer |
| `@halogenhq/conformance` | The npm package of the suites that every renderer passes |

An application depends on `halogen` and its renderer's crate, `halogen-react`. It needs the npm packages only for frontend code of its own, such as a [theme](../extending/themes.md) or an [asset module](../extending/asset-modules.md).

## Features

Before 1.0, features land in the latest minor release. From 1.0 on, they land in the latest major release. A pull request that adds a feature targets `main`.

## Bug fixes

Before 1.0, bug fixes ship as patch releases of the latest minor release only. From 1.0 on, the latest major release gets bug fixes, and so does the major release before it, until the next major release ships.

## Security fixes

Before 1.0, security fixes go to the latest minor release only. From 1.0 on, the latest major release gets them, and the major release before it keeps getting them for a year after its successor ships.

A supported Halogen version may run on a Rust toolchain or a Laravel for Rust release whose own fixes have ended, so keep both up to date as well. To report a vulnerability, follow [Reporting a vulnerability](security-policy.md).

## Rust

`rust-version` in Halogen's `Cargo.toml` names the oldest toolchain a release supports, 1.99 for 0.2. CI checks the workspace on that toolchain and runs tests on stable. The compile-fail snapshots use the pinned toolchain in the test workflow. Only a minor release raises it.

## Laravel for Rust

Halogen requires `laravel-rust` with a caret requirement, `0.3.0` for Halogen 0.2. A Halogen release therefore works with every Laravel for Rust release of the same minor version from the one it names, and Cargo resolves a single `laravel-rust` for your application and Halogen.

CI tests three releases of the framework: the oldest one Halogen supports, the latest release, and the framework's `0.x` branch. A minor version of Laravel for Rust beyond the supported one, such as 0.4, takes a Halogen minor release, as 0.3 took Halogen 0.2.

Halogen calls only the framework's documented API. It never uses an item that is `#[doc(hidden)]` or whose name starts with `__`, so a framework release that keeps its documented API keeps Halogen working.

## Databases

Halogen runs on every engine Laravel for Rust drives. CI runs Halogen's whole feature suite and a browser smoke on each engine's oldest and newest supported release:

| Engine | Versions tested | Cargo feature |
|---|---|---|
| PostgreSQL | 15 and 19 | `database-postgres` |
| MySQL | 8.4 and 9.7, the long-term releases | `database-mysql` |
| MariaDB | 10.11 and 12.3, the long-term releases | `database-mysql` |
| SQLite | The version Laravel for Rust's driver bundles | `database-sqlite` |

`halogen` names no database driver: it enables laravel-rust's `database` feature, and the driver feature your application enables completes it. A version leaves the table when its vendor ends its support. What differs between engines, such as search and ordering, is in [Databases](../production/databases.md).

## The schema

The builders produce JSON, the schema, which the panel's renderer and your components draw. It carries a version of its own, `v`, which is `1`.

- **`v` changes only when the shape breaks,** which only a major release of Halogen may do. The renderer of a release renders the version before its own as well.
- **A renderer names the schema version it renders,** as its crate was compiled. The panel refuses to boot with a renderer built for another version than its own, and names the version it needs, so `halogen` and `halogen-react` of different schema versions never serve a page together.
- **The keys of version 1 are the contract.** The contract covers each page's props too, which are typed in Rust and generated into `@halogenhq/core`'s TypeScript, and the write events your listeners and plugins receive: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`.
- **Within a version,** a release only adds keys that a payload may leave out, so JSON an older release produced still renders.

CI holds the promise. The builders generate a corpus of every built-in component, layout, column, filter and action, in each of its states, into `packages/conformance/corpus/v{n}`. `@halogenhq/conformance` ships the corpus with the cases each renderer runs, and the React renderer renders the corpus of every version it supports with no unknown component, console error or accessibility violation. Each frozen version has a checksum file, `v{n}.sha256`. CI rejects changed or removed cases. An additional case goes in a separate file with its checksum. See [Schema](../reference/schema.md) and [The renderer contract](../extending/renderer-contract.md).

## Renames

Before 1.0, a minor release renames without an alias: the release that makes a rename updates every use in Halogen, and its upgrade guide gives you the before and after.

From 1.0 on, a minor release removes no name without warning:

- A renamed Rust item, such as a builder method, keeps its old name for one minor release as an alias marked ``#[deprecated(since = "1.1.0", note = "renamed to `new_name`")]``, so the compiler points at every use. The minor release after it removes the alias.
- A renamed schema key is read under its old name as well for one minor release, by the server and by the renderer, and the corpus of its version keeps rendering.
- The [upgrade guide](upgrade/index.md) has a page for each minor release, which lists what to change and how likely each change is to affect your application.

## See also

- How-to: [Upgrade guide](upgrade/index.md)
- Reference: [Changelog](changelog.md)
- Reference: [Databases](../production/databases.md)
- Reference: [Schema](../reference/schema.md)
