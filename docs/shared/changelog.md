---
title: "Changelog"
description: Halogen's release history, one section of the repository's changelog per release, with the upgrade guide that each release needs.
type: reference
related:
  - upgrade
  - shared/support-policy
  - shared/schema
---

Halogen's release history is the repository's [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md). Every package shares one version, so one section covers a release of the crates and the npm packages together, with the Go module's source at the same commit.

## Releases

| Release | Date | Changes | Upgrade guide |
|---|---|---|---|
| 0.4.1 | 2026-12-17 | [Changes in 0.4.1](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#041---2026-12-17) | None: security fixes, with no change to an application's code |
| 0.4.0 | 2026-12-17 | [Changes in 0.4.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#040---2026-12-17) | [Upgrade to 0.4 from 0.3](../rust/upgrade/0-4.md) |
| 0.3.0 | 2026-12-15 | [Changes in 0.3.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#030---2026-12-15) | [Upgrade to 0.3 from 0.2](../rust/upgrade/0-3.md) |
| 0.2.0 | 2026-12-10 | [Changes in 0.2.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#020---2026-12-10) | [Upgrade to 0.2 from 0.1](../rust/upgrade/0-2.md) |
| 0.1.0 | 2026-12-08 | [Changes in 0.1.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#010---2026-12-08) | The first preview release |

Each release has a GitHub release titled with its version, whose notes are its section. From 0.2.0 on, each version heading in `CHANGELOG.md` links the release's diff from the one before it.

The [Unreleased](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#unreleased) section collects what `main` holds after 0.4.1. It names no installable version. The next release's upgrade guide gives the steps for each breaking change it records.

The Go module carries pseudo-versions until its first tag, which comes with Go parity. Its [upgrade guides](../go/upgrade/index.md) follow the same releases, and between two revisions of one release you compare the source.

## Reading a section

A section groups its entries by effect: Security, Added, Changed, Removed and Fixed. From 0.2.0 on, the section of a minor opens with a link to its upgrade guide. The guide gives the steps an application takes, with the compiler's errors and each replacement. Read both before you raise a dependency.

A section can record a change to the schema beside the API's. The schema has its own version, which the product's version doesn't give: 0.3.0 [renamed several JSON flags](../rust/upgrade/0-3.md#schema-flags) and kept schema version 1. The [schema reference](schema.md#versioning) says how the two versions relate.

## Choosing a line

The [support policy](support-policy.md) says which line receives fixes: before 1.0, the latest minor, 0.4. Before 1.0, a minor release may require changes to an application. Take the backend and the renderer from the same release, so an extension builds against the renderer that the panel serves.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Release and support policy](support-policy.md)
- Reference: [Schema structure](schema.md)
