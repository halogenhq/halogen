# Version support policy

- [Supported versions](#supported-versions)
- [New features](#new-features)
- [Bug fixes](#bug-fixes)
- [Security fixes](#security-fixes)
- [Rust and Laravel for Rust](#rust-and-laravel-for-rust)

## Supported versions

| Version | Rust | Laravel for Rust | Bug fixes | Security fixes |
|---|---|---|---|---|
| 0.1 | 1.99 or later | 0.1.2 or later, below 0.2 | Not released yet | Not released yet |

Halogen follows [Semantic Versioning](https://semver.org): before 1.0, a minor release may break your code, and a patch release doesn't. The three crates, `halogen`, `halogen-macros` and `halogen-schema`, are released together with one version, and the React bundle ships inside `halogen`, so they always match. Depend on `halogen` only.

## New features

New features land in the latest minor release before 1.0, and in the latest major release from 1.0 on. A pull request for a feature targets `main`.

## Bug fixes

Before 1.0, only the latest minor release gets bug fixes, as a patch release; upgrade to it to get them. From 1.0 on, the latest major release gets bug fixes, and the one before it gets them until the next major release ships.

## Security fixes

Before 1.0, only the latest minor release gets security fixes. From 1.0 on, the latest major release gets them, and the one before it for a year after the next major release ships.

Report a vulnerability as [`SECURITY.md`](../SECURITY.md) says. A supported Halogen version may still run on a Rust toolchain or a Laravel for Rust release that no longer gets fixes of its own, so keep those up to date too.

## Rust and Laravel for Rust

- **Rust.** `rust-version` in Cargo.toml is the oldest toolchain a release supports, and CI checks the workspace on it. Raising it is a minor release.
- **Laravel for Rust.** Halogen depends on `laravel-rust` with a caret requirement, so a release works with every Laravel for Rust release of the same minor version from the one it names on, and Cargo resolves one `laravel-rust` for your application and Halogen. CI tests the oldest supported release, the latest one and the framework's `0.x` branch. A new minor release of Laravel for Rust, such as 0.2, needs a new Halogen minor release.
- **The schema.** The JSON that the builders produce carries a version, `v`, which changes only when its shape breaks. It freezes at `v1` for Halogen 1.0, so that renderers and plugin components keep working across later major releases.
