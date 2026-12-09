---
title: Changelog
description: Where Halogen records what each release adds, changes, fixes and removes, how the changelog is laid out, and every release so far.
type: reference
related:
  - project/upgrade
  - project/versions
  - project/contributing
---

Halogen's changelog is [`CHANGELOG.md`](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) at the repository's root: every notable change to the crates and the npm packages, release by release.

## Releases

| Version | Date | Changelog | Upgrade guide |
|---|---|---|---|
| 0.1.0 | 2026-12-08 | [0.1.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#010---2026-12-08) | The first release, with nothing to upgrade from |

Each release has a tag, `v{version}` such as `v0.1.0`, and a [GitHub release](https://github.com/halogenhq/halogen/releases) whose notes are its section of the changelog. One version covers every crate and package, so one entry describes the release of all of them ([Version support](versions.md#one-version-for-every-piece)).

## How it's laid out

The changelog follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/):

| Part | Holds |
|---|---|
| `## [Unreleased]` | The changes merged on `main` since the last release, which move under the version's heading when it ships |
| `## [0.1.0] - 2026-12-08` | One section per release, newest first, with its date in ISO form |
| `### Added` | Features: a builder, an option, a command, a page, a hook |
| `### Changed` | Changes to what exists, including every break of the public API, each in bold with the reason |
| `### Fixed` | Bugs, by the area where a user meets them, such as **Lists** or **Forms** |
| `### Removed` | What's gone, with what replaces it |

Within a section, entries are grouped by area in bold, such as **Panels**, **Tables** or **Tenancy (P16)**, and each entry names the Rust or TypeScript API it's about, so a search for a method finds the release that brought it. The links at the end of the file compare each release with the one before it.

## What it records

- Every change to the public API of `halogen`, `halogen-macros`, `halogen-schema`, `halogen-react`, `@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance`.
- Every change a panel user sees: a page, a control, a message, a default.
- Every change to the schema's keys, the pages' props and the write events, which the [schema's promise](versions.md#the-schema) covers.
- The Laravel for Rust, Rust and database versions a release requires.

Changes that neither you nor a panel user can observe, such as a refactor or a test, stay in the git history.

## The changelog and the upgrade guides

The changelog lists what changed. Each minor release's [upgrade guide](upgrade/index.md) turns its breaking entries into steps: who's affected, the compiler or boot error that shows it, and the code before and after. Read the changelog to see what a release brings, and the upgrade guide to move your application to it.

## See also

- How-to: [Upgrade guide](upgrade/index.md)
- Reference: [Version support](versions.md)
- How-to: [Contributing](contributing.md)
