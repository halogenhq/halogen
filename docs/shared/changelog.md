---
title: "Changelog"
description: Halogen's release history, one section of the repository's changelog per release, with the upgrade guide that each release needs.
type: reference
related:
  - upgrade
  - shared/support-policy
  - shared/schema
---

Find changes by product version in [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md). One section covers the crates, npm packages and, from 0.5.0, the Go module.

## Releases

Halogen 0.5.0 runs on Laravel 0.4. The tags `v0.5.0` and `go/v0.5.0` identify the same commit. For the first Go release, follow the [Go upgrade guide](../go/upgrade/0-5.md) if you used a development build. Rust applications start with [Upgrade to 0.5](../rust/upgrade/0-5.md).

Use the [release notes](https://github.com/halogenhq/halogen/releases) to find a version by title. GitHub uses the corresponding changelog section as its notes. Starting at 0.2.0, each version heading links to the diff from the preceding release.

### Releases of every language

| Release | Date | Changes | Upgrade guide |
|---|---|---|---|
| 0.5.0 | 2026-12-21 | [Changes in 0.5.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#050---2026-12-21) | [Upgrade to 0.5 in Rust](../rust/upgrade/0-5.md), [in Go](../go/upgrade/0-5.md) |

### Releases before the first Go tag

| Release | Date | Changes | Upgrade guide |
|---|---|---|---|
| 0.4.1 | 2026-12-17 | [Changes in 0.4.1](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#041---2026-12-17) | Security fixes only. No application changes required. |
| 0.4.0 | 2026-12-17 | [Changes in 0.4.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#040---2026-12-17) | [Upgrade to 0.4 from 0.3](../rust/upgrade/0-4.md) |
| 0.3.0 | 2026-12-15 | [Changes in 0.3.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#030---2026-12-15) | [Upgrade to 0.3 from 0.2](../rust/upgrade/0-3.md) |
| 0.2.0 | 2026-12-10 | [Changes in 0.2.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#020---2026-12-10) | [Upgrade to 0.2 from 0.1](../rust/upgrade/0-2.md) |
| 0.1.0 | 2026-12-08 | [Changes in 0.1.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#010---2026-12-08) | The first preview release |

Go builds from these commits use pseudo-versions. Follow the [Go guides](../go/upgrade/index.md) for the corresponding source changes. Compare the source directly between revisions of the same line.

[Unreleased](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#unreleased) collects changes since the last release. It has no installable version. Check the target minor's guide for breaking changes.

## Reading a section

Look under **Security**, **Added**, **Changed**, **Removed** and **Fixed** for the effects on your application. Starting with 0.2.0, minor releases link to an upgrade guide with compiler errors and replacement calls. Read both before raising dependencies.

Check schema changes separately. For example, [0.3.0 renamed JSON flags](../rust/upgrade/0-3.md#schema-flags) while keeping schema version 1. See [schema versioning](schema.md#versioning).

## Choosing a line

Before 1.0, the [support policy](support-policy.md) limits fixes to the latest minor, 0.5. Moving between minors can require application changes. Match the backend, renderer and any packages used to build extensions to the same release.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Release and support policy](support-policy.md)
- Reference: [Schema structure](schema.md)
