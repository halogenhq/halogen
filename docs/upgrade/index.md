---
title: Upgrade guides
description: Choose a guide from your deployed version, update the panel and renderer together, and verify the result before admitting traffic.
type: how-to
related:
  - getting-started/installation
  - test-and-deploy/set-up-tests
  - test-and-deploy/deployment
  - shared/support-policy
---

Before 1.0, each minor release can change public APIs. Record the deployed revision, commit your dependency files and back up the database.

:::go
Halogen 0.5.0 is the first tagged release for Laravel Go. For a first [installation](../getting-started/installation.md), skip these guides. For a development build, run `go list -m halogenhq.dev/halogen go.laravel.com`. Match the commit at the end of the pseudo-version to the changelog. The 0.3 and 0.4 lines refer to source revisions.
:::

## Choose a starting point

| Starting line | Steps in order |
|---|---|
| 0.4 | [Upgrade to 0.5](0-5.md) |
| 0.3 | [Upgrade to 0.4](0-4.md), test, then [upgrade to 0.5](0-5.md) |

For an intermediate commit, apply only the changes since that commit. Older guides are in the [versioned docs](https://github.com/halogenhq/halogen/tree/v0.5.0/docs/rust/upgrade) and [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).

## Verify each step

1. Match :rust[`halogen` and `halogen-react`]:go[the Halogen module] with compatible plugins. Keep :rust[your database driver feature]:go[`laravel.Options.Drivers`]. Match any `@halogenhq/core` and `@halogenhq/react` dependencies to the release. Refresh lock files and rebuild assets and the binary.
2. Review generated files. :rust[Fix compiler errors and enable `contract-checks` in test dependencies.]:go[Run `go mod tidy`, `go build ./...` and `go vet ./...`. Review `go.mod` and `go.sum`.]
3. Apply migrations to a test database. Resolve boot errors. Run [smoke tests](../test-and-deploy/set-up-tests.md) and check each role's snapshots, allowed and denied writes, actions and custom components.

## Deploy

Drain incompatible jobs on the outgoing build. Hold traffic, preserve the encryption key and migrate once. Run `laravel halogen:doctor --strict` with production settings. Resolve findings, admit traffic and restart workers. Verify a queued task and a file download.
