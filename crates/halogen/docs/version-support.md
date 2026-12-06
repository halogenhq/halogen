# Version support

- [Supported versions](#supported-versions)
- [New features](#new-features)
- [Bug fixes](#bug-fixes)
- [Security fixes](#security-fixes)
- [Rust and Laravel for Rust](#rust-and-laravel-for-rust)
- [The schema](#the-schema)
- [Renames and upgrades](#renames-and-upgrades)

## Supported versions

| Version | Rust | Laravel for Rust | Bug fixes | Security fixes |
|---|---|---|---|---|
| 0.1 | 1.99 or later | 0.2.0 or later, below 0.3 | Not released yet | Not released yet |

Halogen follows [Semantic Versioning](https://semver.org): before 1.0, a minor release may break your code and a patch release doesn't. Everything Halogen releases shares one version, so the pieces always match:

- the crates `halogen`, `halogen-macros` and `halogen-schema`, which describe and serve the panel;
- the crate `halogen-react`, the [renderer](renderers.md) that draws the panel with React and embeds its bundle;
- the npm packages `@halogenhq/core`, the framework-free half of the frontend that every renderer and your own frontend code build on, `@halogenhq/react`, the React renderer's package, and `@halogenhq/conformance`, the suite that a renderer passes.

An application depends on `halogen` and on its renderer's crate, `halogen-react`, and on the npm packages only when it builds frontend code of its own, such as a [custom theme](panel.md#custom-theme) or an [asset module](plugins.md#asset-modules).

## New features

New features land in the latest minor release before 1.0, and in the latest major release from 1.0 on. A pull request for a feature targets `main`.

## Bug fixes

Before 1.0, only the latest minor release gets bug fixes, as patch releases, so upgrade to it to get them. From 1.0 on, the latest major release gets bug fixes, and the major release before it keeps getting them until the next major release ships.

## Security fixes

Before 1.0, only the latest minor release gets security fixes. From 1.0 on, the latest major release gets them, and the major release before it keeps getting them for a year after the next one ships.

[`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) says how to report a vulnerability. A supported Halogen version may run on a Rust toolchain or a Laravel for Rust release whose own fixes have ended, so keep those up to date as well.

## Rust and Laravel for Rust

- **Rust.** `rust-version` in Cargo.toml names the oldest toolchain a release supports, and CI checks the workspace on it. Raising it takes a minor release.
- **Laravel for Rust.** Halogen depends on `laravel-rust` with a caret requirement, so a Halogen release works with every Laravel for Rust release of the same minor version from the one it names on, and Cargo resolves one `laravel-rust` for your application and Halogen. CI tests the oldest supported release, the latest one and the framework's `0.x` branch. A new minor version of Laravel for Rust, such as 0.3, needs a new Halogen minor release.

## The schema

The JSON that the builders produce, which the panel's renderer and plugin components render, carries a version, `v`, which is `1`. It changes only when the shape of the JSON breaks, which only a major release of Halogen may do, and the renderer of a release also renders the version before it.

A renderer names the schema version that its bundle renders, as its crate compiled it. The panel refuses to boot with a renderer built for another version than its own, and says which version it needs, so `halogen` and `halogen-react` of different releases never serve a page together.

- **The keys of version 1 are the contract.** They include the keys reserved for later features, which stay absent until a feature sets them: a table's and a navigation item's `live`, an action's `queued` and `keyBindings`, the `version` of an edited record and the `conflict` flash. The contract also covers each page's props, typed in Rust and generated into `@halogenhq/core`'s TypeScript, and the write events that your listeners and plugins receive: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`.
- **Within a version,** a release only adds keys that a payload may leave out, so JSON that an older release produced still renders.
- **CI proves it.** A corpus of every built-in component, layout, column, filter and action in each of its states is generated from the builders into `packages/conformance/corpus/v{n}`, and `@halogenhq/conformance` ships it with the cases that each renderer runs through its own mount. The React renderer renders the corpus of every version it supports, with no unknown component, console error or accessibility violation, and hosts each kind of custom element by the same cases. Each corpus version has a checksum file, and a test fails when a corpus file changes without it, so no change to the contract goes unreviewed. A feature adds its cases in a file of its own.

## Renames and upgrades

From 1.0 on, a minor release never removes a name without warning:

- A Rust item that is renamed, such as a builder method, keeps its old name for one minor release as an alias marked ``#[deprecated(since = "1.1.0", note = "renamed to `new_name`")]``, so the compiler points at every use. The minor release after it removes the alias.
- A schema key that is renamed is read under its old name too for one minor release, by the server and by the renderer, and the corpus of its version keeps rendering.
- Each minor release has a section in the [upgrade guide](upgrade.md) that lists what to change and how likely each change is to affect your application.

Before 1.0 nothing is published, so a rename has no alias: it changes every use in the same change, the corpus files and their checksums included.
