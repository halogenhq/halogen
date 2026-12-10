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

Halogen's compatibility policy covers its Rust crates, npm packages and schema. Support windows begin at publication.

| Release line | Rust | Laravel for Rust | Bug and security fixes before 1.0 |
|---|---|---|---|
| 0.2 | 1.99 or later | `>=0.3.0, <0.4` | Until publication of 0.3 |
| 0.1 | 1.99 or later | `>=0.2.0, <0.3` | Until publication of 0.2 |

## Supported versions

The workspace's four release crates and three npm packages carry version `0.2.0`. Six packages are published; `@halogenhq/conformance` is a private workspace package. Halogen 0.2 requires Laravel for Rust `^0.3`. The [changelog](changelog.md) dates its 0.2.0 entry 2026-12-10; the maintainer controls publication.

Halogen 0.1.0 was published on crates.io and npm on 2026-12-08, with tag `v0.1.0`, on Laravel for Rust `^0.2`. Its support window ends with 0.2's publication.

Under [Semantic Versioning](https://semver.org), patch releases preserve compatibility. Before 1.0, minor releases may break public APIs. Only the latest published minor release receives fixes; its [upgrade guide](upgrade/index.md) describes the application changes.

## One version for every piece

| Package | Distribution | Responsibility |
|---|---|---|
| `halogen` | crates.io | Panel declarations, builders, handlers and the renderer contract |
| `halogen-macros` | crates.io | Macros re-exported by `halogen`, including `#[halogen::resource]` |
| `halogen-schema` | crates.io | Schema and page-props types, re-exported as `halogen::schema` |
| `halogen-react` | crates.io | The React [renderer](../extending/renderers.md) and its embedded bundle |
| `@halogenhq/core` | npm | Framework-free frontend types, logic, registry and styles |
| `@halogenhq/react` | npm | The React renderer's frontend package |
| `@halogenhq/conformance` | Private workspace | The schema corpus and renderer conformance suites |

All seven packages carry the release version. Install `halogen` and `halogen-react` together. Use the published npm packages when building frontend code, such as a [theme](../extending/themes.md) or [asset module](../extending/asset-modules.md).

## Features

Feature contributions target `main`. Before 1.0, features ship in the latest minor release. From 1.0 onward, they ship in the latest major release.

## Bug fixes

Before 1.0, bug fixes ship as patches to the latest minor release. From 1.0 onward, the latest major release and its predecessor receive bug fixes until the following major release ships.

## Security fixes

Before 1.0, security fixes cover the latest minor release. From 1.0 onward, the latest major release receives security fixes; its predecessor receives them for one year after its successor's publication.

Halogen's support window doesn't extend support from Rust, Laravel for Rust or database vendors. Keep those dependencies supported too. Use [Reporting a vulnerability](security-policy.md) for private reports.

## Rust

The workspace's `rust-version` declares Rust 1.99 as the minimum. CI checks all workspace targets on that toolchain with the committed lock file. The main test matrix uses stable, with a pinned toolchain for compile-fail snapshots on the minimum-dependency leg. Raising the minimum requires a minor release.

## Laravel for Rust

The workspace requires `laravel-rust = "0.3.0"`. This caret requirement accepts 0.3.0 or later below 0.4. CI tests the minimum, the latest compatible release and the framework's `0.x` branch. Supporting another minor line requires a Halogen minor release.

Halogen uses documented framework APIs. Hidden items and names starting with `__` are outside that contract.

## Databases

The application selects its driver. `halogen` enables Laravel for Rust's `database` feature without depending on a driver itself.

| Engine | CI versions | Application feature |
|---|---|---|
| PostgreSQL | 15 and 19 | `database-postgres` |
| MySQL | 8.4 and 9.7 | `database-mysql` |
| MariaDB | 10.11 and 12.3 | `database-mysql` |
| SQLite | The driver's bundled version | `database-sqlite` |

The matrix runs The Forge's feature suite and browser smoke scenarios. A database version leaves the support table when vendor support ends. [Databases](../production/databases.md) describes engine differences in search, ordering and other behavior.

## The schema

Resources and pages carry the schema version as `v`, whose value is `1`. Its contract includes component keys, page props and the write events `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`.

Within a schema version, payload additions must be optional so a renderer can read JSON produced by an older release. A breaking shape requires a major Halogen release and a schema version increment. The renderer contract also requires support for the preceding schema version.

At boot, the panel compares its schema version with the renderer crate's declared version. A mismatch prevents serving pages and reports the required renderer version.

Builders generate cases in `packages/conformance/corpus/v{n}`. Every renderer runs them through `@halogenhq/conformance`, checking for unknown components, console errors and accessibility violations. Frozen cases are protected by `v{n}.sha256`; additional cases use separate files with checksums. See [Schema](../reference/schema.md) and [The renderer contract](../extending/renderer-contract.md).

## Renames

Before 1.0, a minor release can rename an API without a compatibility alias. Its upgrade guide gives the application changes.

From 1.0 onward, a renamed Rust item retains a deprecated alias for one minor release. A renamed schema key remains readable under both names by server and renderer for the same period. The following minor release removes the alias; frozen schema cases remain part of the renderer's contract.

## See also

- How-to: [Upgrade guide](upgrade/index.md)
- Reference: [Changelog](changelog.md)
- Reference: [Databases](../production/databases.md)
- Reference: [Reporting a vulnerability](security-policy.md)
