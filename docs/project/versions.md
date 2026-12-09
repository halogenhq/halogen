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

Halogen’s compatibility policy covers its Rust crates, npm packages and schema; release support starts with publication.

| Release line | Rust | Laravel for Rust | Bug and security fixes before 1.0 |
|---|---|---|---|
| 0.2 API line | 1.99 or later | `>=0.3.0, <0.4` | Until publication of 0.3 |
| 0.1 API line | 1.99 or later | `>=0.2.0, <0.3` | Until publication of 0.2 |

## Supported versions

The table describes the API lines used by the upgrade guides. The repository’s workspace and npm manifests carry `0.1.0`, while its Laravel for Rust requirement is `0.3.0`. Read the [release history](changelog.md) to distinguish a repository milestone from a published artifact. The local `v0.1.0` tag identifies milestone M1; a tag alone does not start a support window.

Under [Semantic Versioning](https://semver.org), a patch release preserves compatibility. Before 1.0, a minor release may break the public API. Only the latest published minor release receives fixes; its [upgrade guide](upgrade/index.md) describes the work required to adopt it.

## One version for every piece

| Package | Responsibility |
|---|---|
| `halogen` | Panel declarations, builders, handlers and the renderer contract |
| `halogen-macros` | Macros re-exported by `halogen`, including `#[halogen::resource]` |
| `halogen-schema` | Schema and page-props types, re-exported as `halogen::schema` |
| `halogen-react` | The React [renderer](../extending/renderers.md) and its embedded bundle |
| `@halogenhq/core` | Framework-free frontend types, logic, registry and styles |
| `@halogenhq/react` | The React renderer’s frontend package |
| `@halogenhq/conformance` | The schema corpus and renderer conformance suites |

All seven packages use one release version. An application installs `halogen` and `halogen-react` together. It needs npm packages when building frontend code of its own, such as a [theme](../extending/themes.md) or an [asset module](../extending/asset-modules.md).

## Features

Feature contributions target `main`. Before 1.0, features ship in the latest minor release. From 1.0 onward, they ship in the latest major release.

## Bug fixes

Before 1.0, bug fixes ship as patches to the latest minor release. From 1.0 onward, the latest major release and its predecessor receive bug fixes until the following major release ships.

## Security fixes

Before 1.0, security fixes cover the latest minor release. From 1.0 onward, the latest major release receives security fixes, and its predecessor receives them for one year after its successor’s publication.

Halogen’s support window does not extend the support provided by Rust, Laravel for Rust or a database vendor. Keep those dependencies supported too. Use [Reporting a vulnerability](security-policy.md) for private reports.

## Rust

The workspace’s `rust-version` declares a minimum of Rust 1.99. CI checks all workspace targets on that toolchain with the committed lock file. The main test matrix uses stable, with a pinned toolchain for compile-fail snapshots on the minimum-dependency leg. Raising the minimum requires a minor release.

## Laravel for Rust

The workspace requires `laravel-rust = "0.3.0"`, a caret requirement accepting compatible 0.3 releases. CI tests the minimum requirement, the latest compatible release and the framework’s `0.x` branch. Support for another minor line requires a Halogen minor release.

Halogen uses documented framework APIs. Hidden items and names starting with `__` are outside that contract.

## Databases

The application selects its driver. `halogen` enables Laravel for Rust’s `database` feature without depending on a driver itself.

| Engine | CI versions | Application feature |
|---|---|---|
| PostgreSQL | 15 and 19 | `database-postgres` |
| MySQL | 8.4 and 9.7 | `database-mysql` |
| MariaDB | 10.11 and 12.3 | `database-mysql` |
| SQLite | The driver’s bundled version | `database-sqlite` |

The matrix runs The Forge’s feature suite and browser smoke scenarios. A database version leaves the support table when vendor support ends. [Databases](../production/databases.md) describes differences in search, ordering and other engine behavior.

## The schema

Resources and pages carry the schema version as `v`, whose value is `1`. Its contract includes component keys, page props and the write events `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`.

Within a schema version, additions must be optional in payloads, so a renderer can read JSON produced by an older release. A breaking shape requires a major Halogen release and a schema version increment. The renderer contract requires support for the preceding schema version as well.

At boot, the panel compares its schema version with the version declared by the renderer crate. A mismatch prevents the panel from serving pages and reports the version the renderer must target.

The builders generate cases in `packages/conformance/corpus/v{n}`. Each renderer runs these through `@halogenhq/conformance`, checking for unknown components, console errors and accessibility violations. Frozen cases are protected by `v{n}.sha256`; additional cases use separate files with checksums. See [Schema](../reference/schema.md) and [The renderer contract](../extending/renderer-contract.md).

## Renames

Before 1.0, a minor release can rename an API without a compatibility alias. Its upgrade guide gives the application changes.

From 1.0 onward, a renamed Rust item retains a deprecated alias for one minor release. A renamed schema key remains readable under both names by the server and renderer for the same period. The following minor release removes the alias; frozen schema cases remain part of the renderer’s contract.
