---
title: "Release and support policy"
description: Product release lines, fix coverage, synchronized package versions, schema compatibility and immutable release tags.
type: reference
related:
  - shared/changelog
  - shared/schema
  - shared/security-policy
  - upgrade
---

Halogen releases its backend packages and frontend packages as one product. Package versions, framework compatibility and schema versions answer different questions.

## Supported lines

Before 1.0, only the latest minor receives bug and security fixes. A minor release can change public APIs; its upgrade guide describes the required application edits. Patch releases preserve compatibility within that line.

| Line | Fix coverage |
|---|---|
| 0.2 | Supported until the next minor release |
| 0.1 | Superseded by 0.2 |

The [changelog](changelog.md) records published releases. Each edition's [requirements reference](../rust/getting-started/compatibility.md) gives its compiler, framework and database compatibility. Vendor support periods remain separate from Halogen's coverage.

## One version for every package

| Distribution | Packages |
|---|---|
| Backend packages | `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react` and the Go module `halogenhq.dev/halogen` |
| Public npm | `@halogenhq/core`, `@halogenhq/react` |
| Private workspace | `@halogenhq/conformance` |

Use matching Halogen releases for the renderer and backend, and for npm packages used to build extensions. One changelog and edition-specific upgrade procedures describe each product release.

The Go module joins tagged product releases when it reaches parity. Before that, it resolves by commit pseudo-version and carries no tagged API promise. Once it joins, `go/vX.Y.Z` and `vX.Y.Z` identify the same commit. A major module version from 2 onward adds the required `/v2` or later suffix to its module path.

## Feature and fix policy

Features target the development branch and ship in the latest release line. Before 1.0 that is the latest minor. From 1.0 onward, features target the latest major; bug fixes cover that major and its predecessor until the following major ships.

Security fixes before 1.0 cover the latest minor. From 1.0 onward, the latest major and its predecessor receive security fixes; the predecessor's security window lasts one year after its successor's release. Report security problems through [private vulnerability reporting](security-policy.md).

## Tags and publication

The release workflow prepares a release branch from the handwritten changelog section, updates package versions and runs CI. Publication waits for the release commit's checks, publishes its packages, creates the tags and GitHub release, then merges the release branch.

Tags never move. A bad release is corrected by another release; a broken Go module version is retracted in a later module release. Prerelease identifiers mark preview tags and GitHub releases as prereleases.

## Schema compatibility

The wire uses a separate integer, `v: 1`. Package version 0.2 doesn't imply schema version 2. Optional additions can extend a schema major; removed or renamed properties, narrowed types and changed meanings require a schema major.

A breaking wire change belongs to a product major and another contract directory. Renderers support the preceding schema major as well. Frozen corpus cases remain part of conformance. Backend boot compares declared schema versions of renderer and extension bundles before serving pages.

## Documentation lines

`0.x` serves release documentation; `main` serves the development line. Read the docs matching your application's resolved packages. Edition switching keeps the version, page and anchor where the counterpart exists. Shared pages describe the same wire and browser behavior for both editions.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Schema versioning](schema.md#versioning)
- Reference: [Release history](changelog.md)
- Reference: [Report a vulnerability](security-policy.md)
