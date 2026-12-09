# Version support

- [Supported versions](#supported-versions)
- [Features](#features)
- [Bug fixes](#bug-fixes)
- [Security fixes](#security-fixes)
- [Rust and Laravel for Rust](#rust-and-laravel-for-rust)
- [The schema](#the-schema)
- [Renames and upgrades](#renames-and-upgrades)

## Supported versions

| Version | Rust | Laravel for Rust | Bug fixes | Security fixes |
|---|---|---|---|---|
| 0.2 | 1.99 or later | 0.3.0 or later, below 0.4 | Not released yet | Not released yet |
| 0.1 | 1.99 or later | 0.2.0 or later, below 0.3 | Not released yet | Not released yet |

Halogen follows [Semantic Versioning](https://semver.org). Before 1.0, a minor release may break your code, and a patch release never does.

Everything Halogen releases carries the same version, so its pieces always match one another:

| Piece | What it is |
|---|---|
| `halogen`, `halogen-macros`, `halogen-schema` | The crates that describe the panel and serve it |
| `halogen-react` | The crate of the [renderer](renderers.md) that draws the panel with React, with its bundle embedded |
| `@halogenhq/core` | The npm package of the frontend's framework-free half, which every renderer and your own frontend code build on |
| `@halogenhq/react` | The npm package of the React renderer |
| `@halogenhq/conformance` | The npm package of the suite that every renderer passes |

An application depends on `halogen` and on its renderer's crate, `halogen-react`. It needs the npm packages only for frontend code of its own, such as a [custom theme](panel.md#custom-theme) or an [asset module](plugins.md#asset-modules).

## Features

Before 1.0, features land in the latest minor release. From 1.0 on, they land in the latest major release. A pull request that adds a feature targets `main`.

## Bug fixes

Before 1.0, bug fixes ship as patch releases of the latest minor release only, so upgrade to that release to get them. From 1.0 on, the latest major release gets bug fixes, and so does the major release before it, until the next major release ships.

## Security fixes

Before 1.0, security fixes go to the latest minor release only. From 1.0 on, the latest major release gets them, and the major release before it keeps getting them for a year after its successor ships.

To report a vulnerability, follow [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md). A supported Halogen version may run on a Rust toolchain or a Laravel for Rust release whose own fixes have ended, so keep both up to date as well.

## Rust and Laravel for Rust

- **Rust.** `rust-version` in Cargo.toml names the oldest toolchain that a release supports, and CI checks the workspace on that toolchain. Only a minor release raises it.
- **Laravel for Rust.** Halogen requires `laravel-rust` with a caret requirement. A Halogen release therefore works with every Laravel for Rust release of the same minor version, from the one it names on, and Cargo resolves a single `laravel-rust` for your application and Halogen. CI tests the oldest supported release, the latest release and the framework's `0.x` branch. A minor version of Laravel for Rust beyond the supported one, such as 0.4, takes a Halogen minor release, as 0.3 took Halogen 0.2.

## The schema

The builders produce JSON, which the panel's renderer and plugin components render. It carries a version of its own, `v`, which is `1`. `v` changes only when the shape of the JSON breaks, which only a major release of Halogen may do, and the renderer of a release renders the version before its own as well.

A renderer names the schema version that its bundle renders, as its crate was compiled. The panel refuses to boot with a renderer built for another version than its own, and says which version it needs, so `halogen` and `halogen-react` of different schema versions never serve a page together.

- **The keys of version 1 are the contract.** They include the keys that later features reserve, which stay absent until a feature sets them: a table's and a navigation item's `live`, an action's `queued` and `keyBindings`, an edited record's `version` and the `conflict` flash. The contract covers each page's props as well, which are typed in Rust and generated into `@halogenhq/core`'s TypeScript, and the write events that your listeners and plugins receive: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`.
- **Within a version,** a release only adds keys that a payload may leave out, so JSON that an older release produced still renders.
- **CI proves it.** The builders generate a corpus of every built-in component, layout, column, filter and action, in each of its states, into `packages/conformance/corpus/v{n}`. `@halogenhq/conformance` ships the corpus with the cases that each renderer runs through its own mount. The React renderer renders the corpus of every version it supports with no unknown component, console error or accessibility violation, and hosts each kind of custom element through the same cases. Each version's corpus has a checksum file, `v{n}.sha256`, and a test fails when a corpus file changes without its checksum, so every change to the contract gets reviewed. A feature adds its cases in a file of its own.

## Renames and upgrades

From 1.0 on, a minor release removes no name without warning:

- A Rust item that is renamed, such as a builder method, keeps its old name for one minor release as an alias marked ``#[deprecated(since = "1.1.0", note = "renamed to `new_name`")]``, so the compiler points at every use. The minor release after it removes the alias.
- A schema key that is renamed is read under its old name as well for one minor release, by the server and by the renderer, and the corpus of its version keeps rendering.
- The [upgrade guide](upgrade.md) has a section for each minor release, which lists what to change and how likely each change is to affect your application.

Before 1.0 nothing is published, so a rename keeps no alias: the change that makes it updates every use, the corpus files and their checksums included.
