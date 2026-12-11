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

Halogen releases its backend packages and its frontend packages as one product. Package versions, framework compatibility and schema versions answer different questions.

## Supported lines

Before 1.0, the latest minor alone receives bug and security fixes. A minor release may change public APIs, and its upgrade guide describes the edits an application makes. A patch release keeps compatibility within its line.

| Line | Fix coverage |
|---|---|
| 0.2 | Supported until the next minor release |
| 0.1 | Superseded by 0.2 |

The [changelog](changelog.md) records the published releases. Each edition's [requirements reference](../rust/getting-started/compatibility.md) gives its compiler, framework and database compatibility, and [what plugins and themes rely on](../rust/getting-started/compatibility.md#what-plugins-and-themes-rely-on) across releases. Vendors' support periods are separate from Halogen's coverage.

## One version for every package

| Distribution | Packages |
|---|---|
| Backend packages | `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react` and the Go module `halogenhq.dev/halogen` |
| npm | `@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance` |

Use the renderer and the backend of the same Halogen release, and the npm packages of that release to build extensions and to run the conformance suites. One changelog, and each edition's upgrade guides, describe every product release.

The Go module joins the tagged product releases when it reaches parity. Until then it resolves by a commit's pseudo-version and carries no tagged API promise. From then on, `go/vX.Y.Z` and `vX.Y.Z` name the same commit. A major module version from 2 on adds the `/v2` suffix, or the later one, to its module path.

## Feature and fix policy

Features target the development branch and ship in the latest release line. Before 1.0 that is the latest minor. From 1.0, features target the latest major, and bug fixes cover that major and the one before it until the following major ships.

Before 1.0, security fixes cover the latest minor. From 1.0, the latest major and the one before it receive security fixes, the one before for a year after its successor's release. Report security problems through [private vulnerability reporting](security-policy.md).

## Tags and publication

The release workflow prepares a release branch from the handwritten changelog section, writes the packages' versions and runs CI. Publication waits for the release commit's checks, publishes its packages, creates the tags and the GitHub release, then merges the release branch.

Tags never move. A bad release is corrected by another release, and a broken Go module version is retracted in a later module release. A prerelease identifier marks a preview's tag and GitHub release as a prerelease.

## Schema compatibility

The wire carries a separate integer, `v: 1`: package version 0.2 doesn't mean schema version 2. Optional additions extend a schema major; a removed or renamed property, a narrowed type or a changed meaning needs a new schema major.

A breaking wire change belongs to a product major and a new contract directory. A renderer reads the schema major before its own too, and the frozen corpus cases stay part of conformance. A plugin's bundle reads its own schema version only, so the backend's boot compares the declared schema version of the renderer, of each plugin and of each asset module with its own before it serves a page. The [schema reference](schema.md#versioning) explains why the two differ.

## Documentation lines

`0.x` serves the release documentation and `main` the development line. Read the docs that match your application's resolved packages. Switching editions keeps the version, the page and the anchor where the other edition has them. Shared pages describe the same wire and browser behavior for both editions.

## See also

- How-to: [Upgrade an application](../rust/upgrade/index.md)
- Reference: [Schema versioning](schema.md#versioning)
- Reference: [Release history](changelog.md)
- Reference: [Report a vulnerability](security-policy.md)
