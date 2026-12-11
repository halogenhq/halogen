---
title: "Changelog"
description: Published release history and the canonical change record shared by Halogen packages and editions.
type: reference
related:
  - upgrade
  - shared/support-policy
  - shared/schema
---

The repository's [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) is Halogen's canonical release history. It records changes across backend packages, core and renderers under the same product version.

## Releases

| Release | Release date | Migration |
|---|---|---|
| 0.2.0 | 2026-12-10 | [0.2 upgrade guide](../rust/upgrade/0-2.md) |
| 0.1.0 | 2026-12-08 | First preview release |

Each release's GitHub notes use its changelog section. The unreleased section records development changes and doesn't identify an installable release.

## Reading an entry

Entries group changes by their effect: additions, changed behavior, removals and fixes. A release's upgrade guide supplies application steps, compiler diagnostics and replacements. Read both when changing a dependency requirement.

The changelog can describe a schema change alongside API changes. Check the [schema reference](schema.md#versioning) for the independent wire version; the package number alone doesn't identify it.

## Choosing a line

Use the [support policy](support-policy.md) to identify which line receives fixes. Before 1.0, a minor release can require application changes. Matching backend and frontend package releases prevents an extension build from targeting another renderer's API.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Release and support policy](support-policy.md)
- Reference: [Schema structure](schema.md)
