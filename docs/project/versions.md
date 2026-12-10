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

Halogen's compatibility policy covers its Rust crates, npm packages and schema.

| Release line | Rust | Laravel for Rust | Bug and security fixes before 1.0 |
|---|---|---|---|
| 0.2 | 1.99 or later | `>=0.3.0, <0.4` | Supported until 0.3 is released |
| 0.1 | 1.99 or later | `>=0.2.0, <0.3` | Support ended with the release of 0.2 |

## Supported versions

Halogen 0.2.0 was released on 2026-12-10 and requires Laravel for Rust `^0.3`. The four Rust crates, `@halogenhq/core` and `@halogenhq/react` are published at `0.2.0`. The private workspace package `@halogenhq/conformance` carries the same version. The [changelog](changelog.md) describes the release.

Halogen 0.1.0 was published on crates.io and npm on 2026-12-08 with tag `v0.1.0`. It requires Laravel for Rust `^0.2`. Support for 0.1 ended when 0.2 was released.

Patch releases preserve compatibility under [Semantic Versioning](https://semver.org). Before 1.0, minor releases may break public APIs, and only the latest minor release receives fixes. Follow its [upgrade guide](upgrade/index.md) for the required application changes.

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

Every package carries the release version. Install `halogen` together with `halogen-react`. For frontend code, including a [theme](../extending/themes.md) or [asset module](../extending/asset-modules.md), use the published npm packages.

## Features

Contribute features to `main`. Before 1.0, features ship in the latest minor release; from 1.0 onward, they ship in the latest major release.

## Bug fixes

Before 1.0, the latest minor release receives bug fixes as patches. From 1.0 onward, the latest major release and its predecessor receive bug fixes until the following major release ships.

## Security fixes

Before 1.0, the latest minor release receives security fixes. From 1.0 onward, security fixes cover the latest major release and its predecessor. The predecessor's coverage lasts for one year after its successor's release.

Rust, Laravel for Rust and database vendors have their own support periods; Halogen's coverage doesn't extend them. Keep those dependencies supported and use [Reporting a vulnerability](security-policy.md) for private reports.

## Rust

The workspace declares a minimum of Rust 1.99 through `rust-version`. CI checks every workspace target on that toolchain with the committed lock file. The main test matrix runs on stable; the minimum-dependency leg pins a toolchain for compile-fail snapshots. Raising the Rust minimum requires a minor release.

## Laravel for Rust

The workspace declares `laravel-rust = "0.3.0"`, a caret requirement accepting 0.3.0 or later below 0.4. CI tests the minimum, the latest compatible release and the framework's `0.x` branch. Support for another framework minor line requires a Halogen minor release.

The compatibility contract covers documented framework APIs. Hidden items and names beginning with `__` fall outside it.

## Databases

Select the database driver in your application. The `halogen` crate enables Laravel for Rust's `database` feature and has no driver dependency.

| Engine | CI versions | Application feature |
|---|---|---|
| PostgreSQL | 15 and 19 | `database-postgres` |
| MySQL | 8.4 and 9.7 | `database-mysql` |
| MariaDB | 10.11 and 12.3 | `database-mysql` |
| SQLite | The driver's bundled version | `database-sqlite` |

CI runs The Forge's feature suite and browser smoke scenarios across this matrix. Database versions leave the support table when vendor support ends. Read [Databases](../production/databases.md) for engine differences in search, ordering and other behavior.

## The schema

Resources and pages identify schema version `1` through `v`. The contract covers component keys, page props and the write events `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`.

Payload additions within a schema version must be optional, allowing renderers to read JSON from older releases. A breaking shape requires both a major Halogen release and a schema version increment. Renderers must also support the preceding schema version.

During boot, the panel checks its schema version against the renderer crate's declared version. If they differ, the panel refuses to serve pages and reports the required renderer version.

Builders produce cases in `packages/conformance/corpus/v{n}`. Each renderer runs the corpus through `@halogenhq/conformance` to check for unknown components, console errors and accessibility violations. The `v{n}.sha256` checksum protects frozen cases; additional cases have separate files and checksums. Read [Schema](../reference/schema.md) and [The renderer contract](../extending/renderer-contract.md) for the contract details.

## Renames

Before 1.0, minor releases may rename APIs without compatibility aliases. The release's upgrade guide describes the application changes.

From 1.0 onward, a Rust rename keeps a deprecated alias for one minor release. Server and renderer accept both names of a renamed schema key for that same period. The following minor release removes the alias, while frozen schema cases remain part of the renderer contract.

## See also

- How-to: [Upgrade guide](upgrade/index.md)
- Reference: [Changelog](changelog.md)
- Reference: [Databases](../production/databases.md)
- Reference: [Reporting a vulnerability](security-policy.md)
