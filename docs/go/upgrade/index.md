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

Upgrade one minor release at a time. Before 1.0, a minor release can change public APIs. Record the deployed revision and keep a backup of the data before applying migrations.

## Pick the guides you need

Check `go list -m halogenhq.dev/halogen` in your application. Compare that version with your target in the [changelog](../../shared/changelog.md). Follow each guide that covers a Go migration between them, oldest first.

The Go module uses pseudo-versions before its first release tag. For a pair of pseudo-versions, compare the source revisions recorded in them. Check changes to the builders you use, to the generated files you maintain and to the minimum version of Laravel for Go.

## Raise every piece together

The panel and `halogenhq.dev/halogen/react` belong to the same Go module. Use [`go get` with a version or commit](https://go.dev/doc/modules/managing-dependencies) to select the target for `halogenhq.dev/halogen`. Run `go mod tidy` and review `go.mod` and `go.sum` together.

Check the [framework and driver requirements](../getting-started/compatibility.md). Keep the drivers your application registers in `laravel.Options.Drivers`. If your own components or theme import Halogen npm packages, match them to the target revision, update the lock file and rebuild those assets. Rebuild the Go binary to include the renderer's bundle. The [schema version](../../shared/schema.md) has its own compatibility rules.

## Make each version's changes

Read high-impact changes first. Check each affected declaration against the guide, including policies and callbacks. Compare generated files with your application's copies before carrying edits across. If a model changes name, verify which table and route key it uses before migrating data.

## Check the result

Run `go build ./...` and `go vet ./...`. Point `DATABASE_URL` at a dedicated test database and run `go test ./...`. Boot the application, run the [resource smoke tests](../getting-started/quickstart.md) and review schema snapshot differences for each role.

Exercise a permitted write and a refused one. Check that callbacks still run and that a failed write leaves the record intact. `halogentest` validates the pages and JSON responses it reads against the contract. Run [browser tests](../testing/browser-tests.md) for changes to controls or application components.

## Deploy

Keep the application's encryption key stable across instances. Apply the required migrations once and run `halogen:doctor --strict` with the production configuration before admitting traffic. Resolve any findings. Restart workers with the same build, then verify a queued task and a [file download](../deployment/files.md) through the deployed panel.

## See also

- [Reference for release and support policy](../../shared/support-policy.md)
- [Reference for database engines](../reference/databases.md)
- [Testing guide for panels](../testing/index.md)
