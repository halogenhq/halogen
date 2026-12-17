---
title: Upgrade an application
description: Choose a Halogen revision, update the Go module and application assets together, and verify the panel before deployment.
type: how-to
related:
  - getting-started/compatibility
  - shared/changelog
  - testing
  - deployment/files
prerequisites:
  - concepts/schema-and-renderers
---

Upgrade one minor release at a time, so each compiler error and boot problem belongs to one guide. Before 1.0, a minor release can change public APIs. Record the deployed revision and back up the data before you apply migrations.

## Pick the guides you need

Start from the release your application runs, and apply each guide after it in order.

| From | To | Guide |
|---|---|---|
| 0.4 | 0.5 | [Upgrade to 0.5](0-5.md) |
| 0.3 | 0.4 | [Upgrade to 0.4](0-4.md) |

`go list -m halogenhq.dev/halogen` prints the version in your application. The Go module uses pseudo-versions before its first release tag, and each ends in the commit it was built from. Find that commit's release in the [changelog](../../shared/changelog.md). Between two revisions of one release, compare the source: the builders you use, the files that the generators wrote, and the minimum version of Laravel for Go.

## Raise every piece together

The panel and `halogenhq.dev/halogen/react` belong to the same Go module. Use [`go get` with a version or commit](https://go.dev/doc/modules/managing-dependencies) to select the target for `halogenhq.dev/halogen`. Run `go mod tidy` and review `go.mod` and `go.sum` together.

Check the [framework and driver requirements](../getting-started/compatibility.md). A guide says when Laravel for Go has to move as well. Keep the drivers your application registers in `laravel.Options.Drivers`.

If your own components or theme import Halogen's npm packages, match them to the target revision, update the lock file and rebuild those assets. Rebuild the Go binary to include the renderer's bundle. The [schema version](../../shared/schema.md) has its own compatibility rules.

## Make each version's changes

Work in this order:

1. Read the high impact changes, then the medium and the low ones against your code.
2. Fix the errors of `go build ./...` and `go vet ./...`, which reads the tests too.
3. Start the application. The panel returns its [boot problems](../concepts/type-safety.md) together and refuses to serve until you fix them.
4. Check the changes that compile and behave differently. A guide names them near its start.
5. Compare the files that the generators wrote with fresh copies, and carry your edits across.

If a model changes name, check which table and route key it uses before you migrate data.

## Check the result

Run `go build ./...` and `go vet ./...`. Point `DATABASE_URL` at a dedicated test database and run `go test ./...`. Boot the application, run the [resource smoke tests](../getting-started/quickstart.md) and review schema snapshot differences for each role.

Exercise a permitted write and a refused one. Check that callbacks still run and that a failed write leaves the record intact. `halogentest` validates the pages and JSON responses it reads against the contract. Run [browser tests](../testing/browser-tests.md) for changes to controls or application components.

## Deploy

Keep the application's encryption key stable across instances. Apply the required migrations once and run `halogen:doctor --strict` with the production configuration before admitting traffic. Resolve any findings. Restart workers with the same build, then verify a queued task and a [file download](../deployment/files.md) through the deployed panel.

## See also

- [Reference for release and support policy](../../shared/support-policy.md)
- [Reference for database engines](../reference/databases.md)
- [Testing guide for panels](../testing/index.md)
