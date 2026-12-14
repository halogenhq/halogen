---
title: "Changelog"
description: Halogen's release history, one section of the repository's changelog per release, with the upgrade guide that each release needs.
type: reference
related:
  - upgrade
  - shared/support-policy
  - shared/schema
---

Halogen's release history is the repository's [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md). Every package and edition shares one version, so one section covers a release of the crates, the Go module, `@halogenhq/core` and the renderers together.

## Releases

| Release | Date | Changes | Upgrade guide |
|---|---|---|---|
| Unreleased | | [Unreleased](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#unreleased) | [Upgrade to 0.3 from 0.2](../rust/upgrade/0-3.md) |
| 0.2.0 | 2026-12-10 | [0.2.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#020---2026-12-10) | [Upgrade to 0.2 from 0.1](../rust/upgrade/0-2.md) |
| 0.1.0 | 2026-12-08 | [0.1.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#010---2026-12-08) | The first preview release |

The Unreleased section collects what `main` holds since the last release. It names no installable version: its upgrade guide becomes the next release's. A release's GitHub notes are its section.

The Go module carries pseudo-versions until its first tag, which comes with Go parity. Its [upgrade guide](../go/upgrade/index.md) compares revisions instead of releases.

## Reading a section

A section groups its entries by effect: Added, Changed, Removed and Fixed. The upgrade guide of the release gives the steps an application takes, with the compiler's errors and each replacement. Read both before you raise a dependency.

A section can record a change to the schema beside the API's. The schema has its own version, which the package's version doesn't give: the [schema reference](schema.md#versioning) says how they relate.

## Choosing a line

The [support policy](support-policy.md) says which line receives fixes. Before 1.0 a minor release may require changes to an application. Take the backend and the renderer from the same release, so an extension builds against the renderer that the panel serves.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Release and support policy](support-policy.md)
- Reference: [Schema structure](schema.md)
