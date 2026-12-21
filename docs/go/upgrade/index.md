---
title: Upgrade an application
description: Choose a Halogen revision, update the Go module and application assets together, and verify the panel before deployment.
type: how-to
related:
  - getting-started/installation
  - shared/support-policy
  - test-and-deploy
  - test-and-deploy/workers
prerequisites:
  - getting-started/how-it-works
---

Halogen 0.5.0 is the first tagged Go release. If you're adding the panel to an application for the first time, follow [installation](../../getting-started/installation.md). If you've built against a commit, identify the code you deployed before changing dependencies.

## Pick the guides you need

Run `go list -m halogenhq.dev/halogen go.laravel.com`. A Halogen pseudo-version ends with the commit identifier. Compare that revision with the [changelog](../../shared/support-policy.md#changelog). The 0.3 and 0.4 labels below refer to source revisions before the first module tag.

| Starting point | Guides in order |
|---|---|
| Code from the 0.3 line | [Changes through 0.4](0-4.md), then [Upgrade to 0.5](0-5.md) |
| Code from the 0.4 line | [Upgrade to 0.5](0-5.md) |
| Development code from the 0.5 line | [Check dependencies](0-5.md#upgrade-the-dependencies-together) and apply the remaining changes since your commit |

Before 1.0, each minor can change public APIs. Work through one guide at a time and test each step. Between commits on one line, compare the builders you use, generated files and minimum Laravel version. Record the deployed revision, commit the dependency files and back up your data.

## Raise every piece together

The repository tag `go/v0.5.0` gives `halogenhq.dev/halogen` and its `react` package version `v0.5.0`. Use the [module version](https://go.dev/doc/modules/managing-dependencies) from the application root.

```shell
go get halogenhq.dev/halogen@v0.5.0
```

Keep Laravel Go 0.4 (`go.laravel.com v0.4.0` or a later 0.4 patch) and the drivers in `laravel.Options.Drivers`. Check [compatibility](../../getting-started/installation.md#requirements) and select plugin releases that support Halogen 0.5. Laravel 0.5 goes with Halogen 0.6.0.

Match `@halogenhq/core` and `@halogenhq/react` to 0.5.0 if you use them in components, themes or asset modules. Refresh the lock file and rebuild those assets. Rebuild the Go binary to include the renderer. The [schema version](../../shared/schema.md) stays at 1.

## Make each version's changes

1. Read the high, medium and low impact changes. Flag behavior changes that compile without warnings.
2. Update imports and run `go mod tidy`. Review `go.mod` and `go.sum` together. Fix errors from `go build ./...` and `go vet ./...`, including test code.
3. Start the application and resolve the [boot errors](../../getting-started/how-it-works.md#type-safety) the panel reports together. It refuses to serve until they are fixed.
4. Compare generated files with fresh copies and carry your edits across.
5. Apply the guide's storage migrations. If a model changed name, verify its table and route key first.

## Check the result

Run `go build ./...` and `go vet ./...` again. Point `DATABASE_URL` at a dedicated test database and run `go test ./...`. Start the app and [smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests). Review schema snapshot changes for each role.

Exercise the actions your team relies on. Test an allowed write and a denied one. Check callback order and confirm a failed write leaves the record intact. `halogentest` checks pages and JSON responses against the contract. Run [browser tests](../../test-and-deploy/set-up-tests.md#browser-tests) for changed controls and application components.

## Deploy

Finish any queued work the guide requires on the outgoing build. Keep the encryption key stable across instances. Apply each migration once and run `laravel halogen:doctor --strict` with production settings. Resolve findings before admitting traffic.

Restart workers on the same build. Verify a queued task and a [file download](../../test-and-deploy/workers.md#files) through the deployed panel. Review the [production checklist](../../test-and-deploy/deployment.md#checklist).

## See also

- [Reference for release and support policy](../../shared/support-policy.md)
- [Reference for database engines](../../reference/databases.md)
- [Testing guide for panels](../../test-and-deploy/index.md)
